//! Baseline for the fork-specific AST shape: zh-CN keywords, rule nesting,
//! step-less outlines, examples, tags, tables, and docstrings.

use gherkin::{Feature, GherkinEnv, StepType};

fn parse() -> Feature {
    Feature::parse_path("tests/fixtures/conformance.feature", GherkinEnv::default())
        .expect("conformance fixture should parse")
}

#[test]
fn parses_zh_cn_feature_and_background() {
    let feature = parse();
    assert_eq!(feature.keyword, "功能");
    assert_eq!(feature.name, "状态机对拍");
    assert_eq!(feature.tags, ["@feature-tag"]);

    let background = feature.background.expect("feature background");
    assert_eq!(background.keyword, "背景");
    assert_eq!(background.steps.len(), 2);
    assert_eq!(background.steps[0].keyword, "假如");
    assert_eq!(background.steps[0].ty, StepType::Given);
    assert_eq!(background.steps[1].keyword, "而且");
    assert_eq!(background.steps[1].ty, StepType::Given);
}

#[test]
fn keeps_rule_hierarchy_and_hoists_rule_scenarios() {
    let feature = parse();
    assert_eq!(feature.rules.len(), 1);
    let rule = &feature.rules[0];
    assert_eq!(rule.keyword, "规则");
    assert_eq!(rule.name, "状态转移");
    assert_eq!(rule.tags, ["@rule-tag"]);
    assert_eq!(rule.scenarios.len(), 2);

    // Fork specialization: rstest-bdd reads `Feature.scenarios`, so the parser
    // exposes a flattened compatibility view in addition to the rule hierarchy.
    assert_eq!(feature.scenarios.len(), 2);
    assert_eq!(feature.scenarios[0].name, "状态流转");
    assert_eq!(feature.scenarios[1].name, "带表格和文档字符串");
}

#[test]
fn parses_step_less_outline_examples() {
    let feature = parse();
    let outline = &feature.rules[0].scenarios[0];
    assert_eq!(outline.keyword, "场景大纲");
    assert!(outline.steps.is_empty());
    assert_eq!(outline.examples.len(), 1);

    let examples = &outline.examples[0];
    assert_eq!(examples.keyword, "例子");
    let table = examples.table.as_ref().expect("examples table");
    assert_eq!(table.rows.len(), 3);
    assert_eq!(table.rows[0], ["event", "state"]);
    assert_eq!(table.rows[1], ["start", "idle"]);
    assert_eq!(table.rows[2], ["stop", "done"]);
}

#[test]
fn parses_tables_and_docstrings() {
    let feature = parse();
    let scenario = &feature.rules[0].scenarios[1];
    assert_eq!(scenario.keyword, "场景");
    assert_eq!(scenario.steps.len(), 3);

    let table = scenario.steps[0].table.as_ref().expect("step table");
    assert_eq!(table.rows.len(), 2);
    assert_eq!(table.rows[0], ["key", "value"]);
    assert_eq!(table.rows[1], ["a", "1"]);

    let docstring = scenario.steps[2].docstring.as_ref().expect("docstring");
    assert!(docstring.contains("第一行"));
    assert!(docstring.contains("第二行"));
}
#[test]
fn keyword_prefixed_description_is_not_a_directive() {
    let feature = Feature::parse_path(
        "tests/fixtures/description_prefix.feature",
        GherkinEnv::default(),
    )
    .expect("keyword-prefixed description fixture should parse");

    assert_eq!(feature.scenarios.len(), 2);
    assert_eq!(feature.scenarios[0].description.as_deref(), Some("场景描述。"));
    assert_eq!(feature.scenarios[1].keyword, "场景大纲");
}
