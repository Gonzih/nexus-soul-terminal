use serde::{Deserialize, Serialize};

use crate::color::Color;

/// Syntax highlighting colors.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SyntaxColors {
    pub keyword: Color,
    pub string: Color,
    pub number: Color,
    pub comment: Color,
    pub function: Color,
    pub r#type: Color,
    pub operator: Color,
    pub variable: Color,
    pub constant: Color,
    pub punctuation: Color,
}

/// Complete theme definition.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Theme {
    pub name: String,
    pub background: Color,
    pub foreground: Color,
    pub selection: Color,
    pub cursor: Color,
    pub border: Color,
    pub surface: Color,
    pub surface_hover: Color,
    pub accent: Color,
    pub error: Color,
    pub warning: Color,
    pub success: Color,
    pub info: Color,
    pub dim: Color,
    pub syntax: SyntaxColors,
}

impl Theme {
    pub fn dark() -> Self {
        Self {
            name: "soul-dark".into(),
            background: Color::from_hex("#0a0a0f"),
            foreground: Color::from_hex("#e0e0e0"),
            selection: Color::from_hex("#264f78"),
            cursor: Color::from_hex("#00ff88"),
            border: Color::from_hex("#333340"),
            surface: Color::from_hex("#16161e"),
            surface_hover: Color::from_hex("#1e1e2e"),
            accent: Color::from_hex("#7aa2f7"),
            error: Color::from_hex("#f7768e"),
            warning: Color::from_hex("#e0af68"),
            success: Color::from_hex("#9ece6a"),
            info: Color::from_hex("#7dcfff"),
            dim: Color::from_hex("#565f89"),
            syntax: SyntaxColors {
                keyword: Color::from_hex("#bb9af7"),
                string: Color::from_hex("#9ece6a"),
                number: Color::from_hex("#ff9e64"),
                comment: Color::from_hex("#565f89"),
                function: Color::from_hex("#7aa2f7"),
                r#type: Color::from_hex("#2ac3de"),
                operator: Color::from_hex("#89ddff"),
                variable: Color::from_hex("#c0caf5"),
                constant: Color::from_hex("#ff9e64"),
                punctuation: Color::from_hex("#9abdf5"),
            },
        }
    }

    pub fn light() -> Self {
        Self {
            name: "soul-light".into(),
            background: Color::from_hex("#fafafa"),
            foreground: Color::from_hex("#1a1a2e"),
            selection: Color::from_hex("#b4d5fe"),
            cursor: Color::from_hex("#007acc"),
            border: Color::from_hex("#d0d0d0"),
            surface: Color::from_hex("#f0f0f0"),
            surface_hover: Color::from_hex("#e5e5e5"),
            accent: Color::from_hex("#0366d6"),
            error: Color::from_hex("#d73a49"),
            warning: Color::from_hex("#e36209"),
            success: Color::from_hex("#22863a"),
            info: Color::from_hex("#005cc5"),
            dim: Color::from_hex("#959da5"),
            syntax: SyntaxColors {
                keyword: Color::from_hex("#d73a49"),
                string: Color::from_hex("#22863a"),
                number: Color::from_hex("#005cc5"),
                comment: Color::from_hex("#6a737d"),
                function: Color::from_hex("#6f42c1"),
                r#type: Color::from_hex("#005cc5"),
                operator: Color::from_hex("#d73a49"),
                variable: Color::from_hex("#24292e"),
                constant: Color::from_hex("#005cc5"),
                punctuation: Color::from_hex("#24292e"),
            },
        }
    }

    pub fn from_json(json: &str) -> Result<Self, serde_json::Error> {
        serde_json::from_str(json)
    }

    pub fn to_json(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string_pretty(self)
    }
}

impl Default for Theme {
    fn default() -> Self {
        Self::dark()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dark_theme_roundtrip() {
        let theme = Theme::dark();
        let json = theme.to_json().unwrap();
        let parsed = Theme::from_json(&json).unwrap();
        assert_eq!(theme.name, parsed.name);
        assert_eq!(theme.background, parsed.background);
    }

    #[test]
    fn light_theme_exists() {
        let theme = Theme::light();
        assert_eq!(theme.name, "soul-light");
    }
}
