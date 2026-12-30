// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use crate::ir::{Model, RuleIr, RulesIR};
use std::collections::HashMap;
use std::path::{Path, PathBuf};

pub struct SemanticAnalysis;

impl SemanticAnalysis {
    pub fn run(ir: RulesIR, out_dir: &Path) -> RulesIR {
        let crate_root = write_crate_root(&ir, out_dir);
        let args = build_rustc_args(&crate_root);
        let mut resolver = MethodResolver { ir };

        if rustc_driver::catch_fatal_errors(|| {
            rustc_driver::compiler_entrypoint(&args, &mut resolver);
        })
        .is_err()
        {
            eprintln!("warning: rustc compilation had errors during semantic analysis");
        }

        resolver.ir
    }
}

fn write_crate_root(ir: &RulesIR, out_dir: &Path) -> PathBuf {
    let mut buf = String::from("#![allow(warnings)]\n");
    buf.push_str(include_str!("../../rules/src/orphan_rule_marker.rs"));
    for (model, _) in ir {
        let filename = model.src_filename();
        let stem = filename.strip_suffix(".rs").unwrap();
        let source = ir.dir.join(filename);
        buf.push_str(&format!(
            "#[path = r#\"{}\"#]\npub mod rule_{stem};\n",
            source.display()
        ));
    }

    let path = out_dir.join("crate_root.rs");
    std::fs::write(&path, buf).unwrap();
    path
}

fn build_rustc_args(crate_root: &Path) -> Vec<String> {
    let sysroot = get_sysroot();

    let mut args = vec![
        "rustc".to_string(),
        crate_root.to_string_lossy().to_string(),
        "--crate-name".to_string(),
        "rules".to_string(),
        "--crate-type".to_string(),
        "lib".to_string(),
        "--edition".to_string(),
        "2024".to_string(),
        format!("--sysroot={}", sysroot.display()),
    ];

    let artifacts = read_cargo_artifacts();

    // Make transitive deps discoverable, as cargo does.
    let mut lib_dirs: Vec<&Path> = artifacts
        .values()
        .flatten()
        .filter_map(|lib| lib.parent())
        .collect();
    lib_dirs.sort();
    lib_dirs.dedup();
    for dir in lib_dirs {
        args.push("-L".to_string());
        args.push(format!("dependency={}", dir.display()));
    }

    for dep in &[
        "libcc2rs",
        "libcc2rs_macros",
        "libc",
        "nix",
        "jiff",
        "xattr",
    ] {
        let lib = match artifacts.get(*dep).map(Vec::as_slice) {
            Some([lib]) => lib,
            Some([]) | None => panic!("no artifact for crate `{dep}` in cargo's build output"),
            Some(libs) => panic!("multiple artifacts for crate `{dep}`: {libs:?}"),
        };
        args.push("--extern".to_string());
        args.push(format!("{}={}", dep, lib.display()));
    }

    args
}

fn get_sysroot() -> PathBuf {
    let output = std::process::Command::new("rustc")
        .arg("--print=sysroot")
        .output()
        .expect("failed to run rustc --print=sysroot");
    PathBuf::from(String::from_utf8(output.stdout).unwrap().trim())
}

/// Read the output of `cargo build --message-format=json` for this crate and
/// map each library crate name to the artifacts that build produced. The
/// target dir may also hold stale artifacts of the same crates (e.g., from an
/// older toolchain or from `cargo clippy`), so it cannot simply be scanned.
fn read_cargo_artifacts() -> HashMap<String, Vec<PathBuf>> {
    let path = std::env::var("RULE_PREPROCESSOR_ARTIFACTS")
        .expect("RULE_PREPROCESSOR_ARTIFACTS must be set");
    let contents =
        std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("failed to read {path}: {e}"));

    let mut artifacts: HashMap<String, Vec<PathBuf>> = HashMap::new();
    for line in contents.lines() {
        let Ok(msg) = serde_json::from_str::<serde_json::Value>(line) else {
            continue;
        };
        if msg["reason"] != "compiler-artifact" {
            continue;
        }
        let Some(name) = msg["target"]["name"].as_str() else {
            continue;
        };
        let Some(filenames) = msg["filenames"].as_array() else {
            continue;
        };
        let filenames: Vec<PathBuf> = filenames
            .iter()
            .filter_map(|f| f.as_str())
            .map(PathBuf::from)
            .collect();
        let find = |ext: &str| {
            filenames
                .iter()
                .find(|f| f.extension().is_some_and(|e| e == ext))
        };
        let Some(lib) = find("rmeta")
            .or_else(|| find("rlib"))
            .or_else(|| find(std::env::consts::DLL_EXTENSION))
        else {
            continue;
        };
        let libs = artifacts.entry(name.to_string()).or_default();
        if !libs.contains(lib) {
            libs.push(lib.clone());
        }
    }
    artifacts
}

struct FnDecl<'tcx> {
    source_file: String,
    name: String,
    def_id: rustc_span::def_id::DefId,
    body: &'tcx rustc_hir::Body<'tcx>,
}

impl<'tcx> FnDecl<'tcx> {
    fn unsafe_uses(&self, tcx: rustc_middle::ty::TyCtxt<'tcx>) -> UnsafeUses {
        use rustc_hir::intravisit::Visitor;
        let mut finder = UnsafeFinder {
            tcx,
            typeck: tcx.typeck_body(self.body.id()),
            uses: UnsafeUses::default(),
        };
        finder.visit_expr(self.body.value);
        finder.uses
    }
}

/// What a rule body has that needs an unsafe context.
#[derive(Default)]
struct UnsafeUses {
    block: bool,
    op: bool,
}

struct UnsafeFinder<'tcx> {
    tcx: rustc_middle::ty::TyCtxt<'tcx>,
    typeck: &'tcx rustc_middle::ty::TypeckResults<'tcx>,
    uses: UnsafeUses,
}

impl<'tcx> UnsafeFinder<'tcx> {
    fn is_unsafe_op(&self, expr: &'tcx rustc_hir::Expr<'tcx>) -> bool {
        use rustc_hir::def::{DefKind, Res};
        use rustc_middle::ty::TyKind;

        match &expr.kind {
            rustc_hir::ExprKind::Call(callee, _) => {
                let ty = self.typeck.expr_ty_adjusted(callee);
                matches!(ty.kind(), TyKind::FnDef(..) | TyKind::FnPtr(..))
                    && ty.fn_sig(self.tcx).safety().is_unsafe()
            }
            rustc_hir::ExprKind::MethodCall(..) => self
                .typeck
                .type_dependent_def_id(expr.hir_id)
                .is_some_and(|def_id| self.tcx.fn_sig(def_id).skip_binder().safety().is_unsafe()),
            rustc_hir::ExprKind::Unary(rustc_hir::UnOp::Deref, inner) => {
                self.typeck.expr_ty_adjusted(inner).is_raw_ptr()
            }
            rustc_hir::ExprKind::Field(base, _) => self
                .typeck
                .expr_ty_adjusted(base)
                .ty_adt_def()
                .is_some_and(|adt| adt.is_union()),
            rustc_hir::ExprKind::Path(qpath) => match self.typeck.qpath_res(qpath, expr.hir_id) {
                Res::Def(DefKind::Static { mutability, .. }, def_id) => {
                    mutability.is_mut() || self.tcx.is_foreign_item(def_id)
                }
                _ => false,
            },
            rustc_hir::ExprKind::InlineAsm(_) => true,
            _ => false,
        }
    }
}

impl<'tcx> rustc_hir::intravisit::Visitor<'tcx> for UnsafeFinder<'tcx> {
    type NestedFilter = rustc_middle::hir::nested_filter::OnlyBodies;

    fn maybe_tcx(&mut self) -> rustc_middle::ty::TyCtxt<'tcx> {
        self.tcx
    }

    fn visit_block(&mut self, block: &'tcx rustc_hir::Block<'tcx>) {
        let rustc_hir::BlockCheckMode::UnsafeBlock(source) = block.rules else {
            rustc_hir::intravisit::walk_block(self, block);
            return;
        };
        // Like the `unsafe_code` lint, trust the unsafe blocks of the compiler
        // and of the macros that allow internal unsafe, e.g., `panic!`.
        if source == rustc_hir::UnsafeSource::UserProvided && !block.span.allows_unsafe() {
            // The unsafe block of a macro is an unsafe operation of the rule.
            if block.span.from_expansion() {
                self.uses.op = true;
            } else {
                self.uses.block = true;
            }
        }
    }

    fn visit_expr(&mut self, expr: &'tcx rustc_hir::Expr<'tcx>) {
        self.uses.op |= self.is_unsafe_op(expr);
        rustc_hir::intravisit::walk_expr(self, expr);
    }
}

struct MethodResolver {
    ir: RulesIR,
}

impl MethodResolver {
    fn resolve_rule<'tcx>(&mut self, tcx: rustc_middle::ty::TyCtxt<'tcx>, f: &FnDecl<'tcx>) {
        // The refcount model falls back to the unsafe rules it does not have.
        let used_by_refcount = f.source_file.ends_with(Model::Refcount.src_filename())
            || !self
                .ir
                .refcount_ir
                .as_ref()
                .is_some_and(|ir| ir.contains_key(&f.name));
        let Some(file_ir) = self.ir.get_mut(&f.source_file) else {
            return;
        };
        match file_ir.get_mut(&f.name) {
            Some(RuleIr::Fn(_)) => {}
            Some(RuleIr::Type(type_ir)) => {
                let ret_ty = tcx.fn_sig(f.def_id).skip_binder().output().skip_binder();
                let model = if f.source_file.ends_with(Model::Unsafe.src_filename()) {
                    Model::Unsafe
                } else {
                    Model::Refcount
                };
                type_ir.type_info.derives =
                    type_derives(tcx, tcx.param_env(f.def_id), ret_ty, model);
            }
            None => return,
        }

        // A rule is either unsafe as a whole or does nothing unsafe.
        let uses = f.unsafe_uses(tcx);
        assert!(
            !uses.block,
            "{} ({}): rules must not have unsafe blocks; mark the rule unsafe instead",
            f.name, f.source_file
        );
        if tcx.fn_sig(f.def_id).skip_binder().safety().is_unsafe() {
            assert!(
                !used_by_refcount,
                "{} ({}): the refcount model uses this rule, so it must not be unsafe",
                f.name, f.source_file
            );
            assert!(
                uses.op,
                "{} ({}): the rule does no unsafe operation, so it must not be unsafe",
                f.name, f.source_file
            );
        } else {
            assert!(
                !uses.op,
                "{} ({}): the rule does an unsafe operation, so it must be unsafe",
                f.name, f.source_file
            );
        }
    }
}

impl rustc_driver::Callbacks for MethodResolver {
    fn after_analysis(
        &mut self,
        _compiler: &rustc_interface::interface::Compiler,
        tcx: rustc_middle::ty::TyCtxt<'_>,
    ) -> rustc_driver::Compilation {
        for f in iter_fn_decls(tcx) {
            self.resolve_rule(tcx, &f);
        }

        rustc_driver::Compilation::Stop
    }
}

fn iter_fn_decls<'tcx>(tcx: rustc_middle::ty::TyCtxt<'tcx>) -> Vec<FnDecl<'tcx>> {
    let mut result = Vec::new();
    for decl_id in tcx.hir_crate_items(()).free_items() {
        let rustc_hir::OwnerNode::Item(decl) = tcx.hir_owner_node(decl_id.owner_id) else {
            continue;
        };
        let rustc_hir::ItemKind::Fn {
            ident,
            body: body_id,
            ..
        } = decl.kind
        else {
            continue;
        };
        let Some(source_file) = decl_source_file(tcx, decl) else {
            panic!("No source file associated with decl");
        };
        result.push(FnDecl {
            source_file,
            name: ident.name.as_str().to_string(),
            def_id: decl_id.owner_id.to_def_id(),
            body: tcx.hir_body(body_id),
        });
    }
    result
}

fn decl_source_file(
    tcx: rustc_middle::ty::TyCtxt<'_>,
    decl: &rustc_hir::Item<'_>,
) -> Option<String> {
    let filename = tcx.sess.source_map().span_to_filename(decl.span);
    let file_path = match &filename {
        rustc_span::FileName::Real(real) => real.local_path().map(|p| p.to_path_buf()),
        _ => None,
    }?;
    Some(
        file_path
            .canonicalize()
            .unwrap_or(file_path)
            .to_string_lossy()
            .to_string(),
    )
}

fn type_derives<'tcx>(
    tcx: rustc_middle::ty::TyCtxt<'tcx>,
    param_env: rustc_middle::ty::ParamEnv<'tcx>,
    ty: rustc_middle::ty::Ty<'tcx>,
    model: Model,
) -> Vec<String> {
    use rustc_hir::def::{DefKind, Res};
    use rustc_infer::infer::TyCtxtInferExt;
    use rustc_middle::ty::GenericParamDefKind;
    use rustc_span::sym;
    use rustc_trait_selection::infer::InferCtxtExt;

    let lang = tcx.lang_items();
    let derivable = [
        lang.copy_trait(),
        lang.clone_trait(),
        tcx.get_diagnostic_item(sym::Debug),
        tcx.get_diagnostic_item(sym::Default),
        tcx.get_diagnostic_item(sym::PartialEq),
        tcx.get_diagnostic_item(sym::Eq),
        tcx.get_diagnostic_item(sym::PartialOrd),
        tcx.get_diagnostic_item(sym::Ord),
        tcx.get_diagnostic_item(sym::Hash),
    ];

    let libcc2rs = tcx
        .crates(())
        .iter()
        .find(|&&krate| tcx.crate_name(krate).as_str() == "libcc2rs")
        .map(|krate| krate.as_def_id());
    let module = libcc2rs.map(|libcc2rs| match model {
        Model::Refcount => libcc2rs,
        Model::Unsafe => tcx
            .module_children(libcc2rs)
            .iter()
            .find(|child| child.ident.name.as_str() == "unsafe_model")
            .and_then(|child| child.res.opt_def_id())
            .expect("libcc2rs has unsafe_model"),
    });
    let model_traits = module
        .into_iter()
        .flat_map(|module| tcx.module_children(module))
        .filter_map(|child| match child.res {
            Res::Def(DefKind::Trait, def_id) => Some((def_id, child.ident.name.to_string())),
            _ => None,
        })
        .filter(|&(def_id, _)| {
            tcx.generics_of(def_id)
                .own_params
                .iter()
                .all(|param| matches!(param.kind, GenericParamDefKind::Type { .. }))
        });

    let infcx = tcx
        .infer_ctxt()
        .build(rustc_middle::ty::TypingMode::non_body_analysis());

    derivable
        .into_iter()
        .flatten()
        .map(|def_id| (def_id, tcx.item_name(def_id).to_string()))
        .chain(model_traits)
        .filter(|&(trait_def_id, _)| {
            let arity = tcx.generics_of(trait_def_id).count();
            let args = std::iter::repeat_n(ty, arity);
            infcx
                .type_implements_trait(trait_def_id, args, param_env)
                .must_apply_modulo_regions()
        })
        .map(|(_, name)| name)
        .collect()
}
