//! 趣味选择相关数据模型。
//!
//! 对应接口：`/choice/answer`、`/choice/drink`、`/choice/food`。
//!
//! 喝什么 / 吃什么返回的是**字符串数组**，直接用 `Vec<String>` 表达，无需模型。

use serde::{Deserialize, Serialize};

/// 答案之书结果。
///
/// 对应接口：`GET /choice/answer`。
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ChoiceAnswer {
    /// 答案正文，例如 `会的`。
    pub answer: String,
    /// 心灵鸡汤（附加的一句话）。
    pub hearten: String,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::response::ApiResponse;

    fn parse<T: serde::de::DeserializeOwned>(raw: &str) -> ApiResponse<T> {
        serde_json::from_str(raw).expect("夹具应当能解析")
    }

    #[test]
    fn parses_fixture() {
        let envelope: ApiResponse<ChoiceAnswer> =
            parse(include_str!("../../tests/fixtures/choice_answer.json"));
        assert!(envelope.is_success());
        let answer = envelope.data.expect("data 不应为空");
        assert!(!answer.answer.is_empty(), "answer 不应为空");
    }

    #[test]
    fn parses_drink_fixture_as_strings() {
        let envelope: ApiResponse<Vec<String>> =
            parse(include_str!("../../tests/fixtures/choice_drink.json"));
        assert!(envelope.is_success());
    }

    #[test]
    fn parses_food_fixture_as_strings() {
        let envelope: ApiResponse<Vec<String>> =
            parse(include_str!("../../tests/fixtures/choice_food.json"));
        assert!(envelope.is_success());
    }

    #[test]
    fn missing_fields_fall_back_to_default() {
        let answer: ChoiceAnswer = serde_json::from_str(r#"{"answer":"会的"}"#).unwrap();
        assert_eq!(answer.answer, "会的");
        assert!(answer.hearten.is_empty());
    }
}
