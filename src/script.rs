use std::collections::{BTreeMap, HashSet};

use oxc_allocator::Allocator;
use oxc_ast::ast::{
    BigIntLiteral, JSXChild, JSXExpression, NumericLiteral, StringLiteral, TSTemplateLiteralType,
    TaggedTemplateExpression, TemplateLiteral,
};
use oxc_ast_visit::{Visit, walk};
use oxc_parser::{ParseOptions, Parser};
use oxc_span::{SourceType, Span};

use crate::extract::{Comment, Extraction, Kind, classify};
use crate::language::Language;

// the parser calls itself for each level of nesting, and a stack overflow ends the process
pub const STACK_SIZE: usize = 256 * 1024 * 1024;

#[derive(Default)]
struct Places {
    literal_ends: HashSet<u32>,
    braces: BTreeMap<u32, Span>,
}

impl<'a> Visit<'a> for Places {
    fn visit_string_literal(&mut self, it: &StringLiteral<'a>) {
        self.literal_ends.insert(it.span.end);
    }

    fn visit_numeric_literal(&mut self, it: &NumericLiteral<'a>) {
        self.literal_ends.insert(it.span.end);
    }

    fn visit_big_int_literal(&mut self, it: &BigIntLiteral<'a>) {
        self.literal_ends.insert(it.span.end);
    }

    fn visit_template_literal(&mut self, it: &TemplateLiteral<'a>) {
        self.literal_ends.insert(it.span.end);
        walk::walk_template_literal(self, it);
    }

    fn visit_ts_template_literal_type(&mut self, it: &TSTemplateLiteralType<'a>) {
        self.literal_ends.insert(it.span.end);
        walk::walk_ts_template_literal_type(self, it);
    }

    fn visit_tagged_template_expression(&mut self, it: &TaggedTemplateExpression<'a>) {
        self.visit_expression(&it.tag);
        walk::walk_template_literal(self, &it.quasi);
    }

    fn visit_jsx_child(&mut self, it: &JSXChild<'a>) {
        if let JSXChild::ExpressionContainer(container) = it
            && let JSXExpression::EmptyExpression(_) = container.expression
        {
            self.braces.insert(container.span.start, container.span);
        }
        walk::walk_jsx_child(self, it);
    }
}

pub fn extract(source: &str, language: Language) -> Extraction {
    let kind = match language {
        Language::TypeScript => SourceType::ts(),
        Language::Tsx => SourceType::tsx(),
        _ => SourceType::jsx(),
    };
    let allocator = Allocator::default();
    let parsed = Parser::new(&allocator, source, kind.with_unambiguous(true))
        .with_options(ParseOptions {
            allow_return_outside_function: true,
            ..ParseOptions::default()
        })
        .parse();
    let mut places = Places::default();
    places.visit_program(&parsed.program);
    let starts: Vec<usize> = std::iter::once(0)
        .chain(source.match_indices('\n').map(|(at, _)| at + 1))
        .collect();
    let comments = parsed
        .program
        .comments
        .iter()
        .map(|found| comment(source, found.span, &places, &starts, language))
        .collect();
    Extraction {
        comments,
        syntax_error: !parsed.diagnostics.is_empty(),
    }
}

fn comment(
    source: &str,
    span: Span,
    places: &Places,
    starts: &[usize],
    language: Language,
) -> Comment {
    let start = span.start as usize;
    let raw = source[start..span.end as usize].trim_end();
    let row = starts.partition_point(|line| *line <= start) - 1;
    let code = &source[starts[row]..start];
    let (kind, text) = classify(raw, language);
    let braces = places
        .braces
        .range(..span.start)
        .next_back()
        .map(|(_, braces)| *braces)
        .filter(|braces| braces.contains_inclusive(span) && kind == Kind::Block);
    let before = code.trim();
    let value = code.trim_end().trim_end_matches([',', ';']).trim_end();
    let end = (starts[row] + value.len()) as u32;
    Comment {
        line: row + 1,
        end_line: row + 1 + raw.matches('\n').count(),
        column: code.chars().count() + 1,
        kind,
        trailing: !(before.is_empty() || braces.is_some() && before == "{"),
        code: code.to_string(),
        text,
        after_literal: places.literal_ends.contains(&end),
        jsx_child: braces.is_some(),
        span: braces.map_or(start..start + raw.len(), |braces| {
            braces.start as usize..braces.end as usize
        }),
    }
}
