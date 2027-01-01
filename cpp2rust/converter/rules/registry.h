#pragma once

// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <clang/AST/ASTContext.h>
#include <clang/AST/Decl.h>
#include <clang/AST/Expr.h>
#include <clang/AST/Type.h>
#include <clang/Sema/Sema.h>

#include <string>
#include <unordered_map>
#include <unordered_set>
#include <vector>

#include "converter/factory.h"
#include "converter/rules/matcher.h"
#include "converter/translation_rule.h"

namespace cpp2rust::RuleRegistry {
struct ExprRuleDecl {
  const clang::NamedDecl *decl;
  TranslationRule::ExprRule rule;
};

struct TypeRuleDecl {
  const clang::NamedDecl *decl;
  TranslationRule::TypeRule rule;
};

struct ForwardingCall {
  const clang::Expr *call;
  unsigned param;

  bool operator==(const ForwardingCall &) const = default;
};

struct RequirementImpl {
  clang::NamespaceDecl *trait;
  const clang::TemplateParameterList *params;
  std::vector<clang::QualType> types;
  std::vector<const clang::FunctionDecl *> methods;
  // The calls that forward arguments to it, with the parameter of their rule
  // that forwards them.
  std::vector<ForwardingCall> calls;
};

void Load(clang::Sema &sema, Model model);

Matcher::Match<TranslationRule::ExprRule> Search(clang::ASTContext &ctx,
                                                 const clang::Expr *expr);
Matcher::Match<TranslationRule::TypeRule> Search(clang::ASTContext &ctx,
                                                 clang::QualType qual_type);

std::vector<unsigned> GetDefaultedGenerics(clang::ASTContext &ctx,
                                           clang::QualType qual_type);

const TranslationRule::ExprRule *GetExprRule(clang::ASTContext &ctx,
                                             const clang::Expr *expr);

std::unordered_set<std::string>
GetBoundTraits(Model model, const std::string &dir, const std::string &name);

clang::QualType GetGenericType(clang::ASTContext &ctx, const clang::Expr *expr,
                               unsigned n);
clang::QualType GetGenericType(clang::ASTContext &ctx, clang::QualType type,
                               unsigned n);

clang::NamespaceDecl *GetRequirement(clang::ASTContext &ctx,
                                     llvm::StringRef trait);

clang::NamespaceDecl *GetEnclosingRequirement(const clang::Decl *decl);

clang::NamespaceDecl *GetConcept(clang::ASTContext &ctx, llvm::StringRef trait);

clang::NamespaceDecl *GetEnclosingConcept(const clang::Decl *decl);

clang::NamespaceDecl *GetOptionalClauses(clang::NamespaceDecl *requirement);

std::vector<clang::QualType>
GetRequirementTypes(const clang::FunctionDecl *method);

// The alias templates of the requirement, each with its type for the impl.
std::vector<std::pair<clang::TypeAliasTemplateDecl *, clang::QualType>>
GetRequirementAliases(clang::Sema &sema, const RequirementImpl &impl);

bool HasExprRule(const clang::FunctionDecl *decl);
bool IsLibcPassthrough(clang::ASTContext &ctx, const clang::Expr *expr);

const clang::FunctionDecl *GetRuleFunction(const clang::Expr *expr);

std::vector<clang::Expr *> GetRuleArgs(clang::Expr *expr, clang::Expr **args,
                                       unsigned num_args);

bool ParamBindsReference(const clang::Expr *expr, unsigned index);

// Whether the rule of expr declares parameter index as an object of a type
// that is passed through a parameter object.
bool ParamIsParameterObject(const clang::Expr *expr, unsigned index);

// The parameter of the rule of expr that is the forwarding reference of
// generic n (Tn &&a), if there is one.
std::optional<unsigned> GetForwardingParam(const clang::Expr *expr, unsigned n);

std::optional<TranslationRule::ReferenceMarker>
GetParamReferenceMarker(clang::ASTContext &ctx, const clang::Expr *expr,
                        unsigned index, const clang::Expr *arg);

bool ParamTakesPointerValue(const clang::Expr *expr, unsigned index);

clang::Expr *BuildParamConversion(clang::ASTContext &ctx,
                                  const clang::Expr *expr, unsigned index,
                                  clang::Expr *arg);

} // namespace cpp2rust::RuleRegistry
