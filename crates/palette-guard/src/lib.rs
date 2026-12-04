//! Accessibility checks for named color palettes.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fmt;
use std::str::FromStr;

/// A complete palette audit specification.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Theme {
    pub schema: u32,
    #[serde(default)]
    pub settings: Settings,
    pub colors: BTreeMap<String, String>,
    #[serde(default)]
    pub contrast: Vec<ContrastRule>,
    #[serde(default)]
    pub distinguish: Vec<DistinguishRule>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Settings {
    pub min_contrast: f64,
    pub min_delta_e: f64,
    pub visions: Vec<Vision>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            min_contrast: 4.5,
            min_delta_e: 0.08,
            visions: vec![
                Vision::Normal,
                Vision::Protanopia,
                Vision::Deuteranopia,
                Vision::Tritanopia,
            ],
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ContrastRule {
    pub name: String,
    pub foreground: String,
    pub background: String,
    pub min: Option<f64>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DistinguishRule {
    pub name: String,
    pub colors: Vec<String>,
    pub min: Option<f64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Vision {
    Normal,
    Protanopia,
    Deuteranopia,
    Tritanopia,
}

impl fmt::Display for Vision {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let value = match self {
            Self::Normal => "normal",
            Self::Protanopia => "protanopia",
            Self::Deuteranopia => "deuteranopia",
            Self::Tritanopia => "tritanopia",
        };
        f.write_str(value)
    }
}

/// An sRGB color with eight-bit channels.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rgb {
    pub red: u8,
    pub green: u8,
    pub blue: u8,
}

impl FromStr for Rgb {
    type Err = String;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        let hex = value
            .strip_prefix('#')
            .ok_or_else(|| "expected #RRGGBB".to_string())?;
        if hex.len() != 6 || !hex.bytes().all(|byte| byte.is_ascii_hexdigit()) {
            return Err("expected exactly six hexadecimal digits after #".to_string());
        }
        Ok(Self {
            red: u8::from_str_radix(&hex[0..2], 16).map_err(|error| error.to_string())?,
            green: u8::from_str_radix(&hex[2..4], 16).map_err(|error| error.to_string())?,
            blue: u8::from_str_radix(&hex[4..6], 16).map_err(|error| error.to_string())?,
        })
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct AuditReport {
    pub schema: u32,
    pub passed: bool,
    pub color_count: usize,
    pub contrast: Vec<ContrastResult>,
    pub distinguish: Vec<DistinguishResult>,
    pub issues: Vec<Issue>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ContrastResult {
    pub rule: String,
    pub foreground: String,
    pub background: String,
    pub ratio: f64,
    pub minimum: f64,
    pub passed: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct DistinguishResult {
    pub rule: String,
    pub first: String,
    pub second: String,
    pub vision: Vision,
    pub delta_e: f64,
    pub minimum: f64,
    pub passed: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct Issue {
    pub code: &'static str,
    pub rule: String,
    pub message: String,
}

/// Parse and validate a TOML theme specification.
pub fn parse_theme(source: &str) -> Result<Theme, String> {
    let theme: Theme = toml::from_str(source).map_err(|error| error.to_string())?;
    validate_theme(&theme)?;
    Ok(theme)
}

fn validate_theme(theme: &Theme) -> Result<(), String> {
    if theme.schema != 1 {
        return Err(format!(
            "unsupported schema {}; expected schema 1",
            theme.schema
        ));
    }
    if theme.colors.is_empty() {
        return Err("colors must not be empty".to_string());
    }
    validate_positive("settings.min_contrast", theme.settings.min_contrast)?;
    validate_positive("settings.min_delta_e", theme.settings.min_delta_e)?;
    if theme.settings.min_contrast > 21.0 {
        return Err("settings.min_contrast cannot exceed 21".to_string());
    }
    if theme.settings.visions.is_empty() {
        return Err("settings.visions must not be empty".to_string());
    }
    for (name, value) in &theme.colors {
        if name.trim().is_empty() {
            return Err("color names must not be empty".to_string());
        }
        value
            .parse::<Rgb>()
            .map_err(|error| format!("color {name:?}: {error}"))?;
    }
    for rule in &theme.contrast {
        validate_rule_name(&rule.name)?;
        resolve_color(theme, &rule.foreground)?;
        resolve_color(theme, &rule.background)?;
        if let Some(minimum) = rule.min {
            validate_positive(&format!("contrast {:?}.min", rule.name), minimum)?;
            if minimum > 21.0 {
                return Err(format!("contrast {:?}.min cannot exceed 21", rule.name));
            }
        }
    }
    for rule in &theme.distinguish {
        validate_rule_name(&rule.name)?;
        if rule.colors.len() < 2 {
            return Err(format!(
                "distinguish {:?} must contain at least two colors",
                rule.name
            ));
        }
        let mut seen = std::collections::BTreeSet::new();
        for color in &rule.colors {
            resolve_color(theme, color)?;
            if !seen.insert(color) {
                return Err(format!(
                    "distinguish {:?} repeats color {:?}",
                    rule.name, color
                ));
            }
        }
        if let Some(minimum) = rule.min {
            validate_positive(&format!("distinguish {:?}.min", rule.name), minimum)?;
        }
    }
    Ok(())
}

fn validate_positive(field: &str, value: f64) -> Result<(), String> {
    if !value.is_finite() || value <= 0.0 {
        return Err(format!("{field} must be finite and greater than zero"));
    }
    Ok(())
}

fn validate_rule_name(name: &str) -> Result<(), String> {
    if name.trim().is_empty() {
        return Err("rule names must not be empty".to_string());
    }
    Ok(())
}

fn resolve_color(theme: &Theme, name: &str) -> Result<Rgb, String> {
    theme
        .colors
        .get(name)
        .ok_or_else(|| format!("unknown color {name:?}"))?
        .parse()
        .map_err(|error| format!("color {name:?}: {error}"))
}

/// Run every configured contrast and distinguishability rule.
pub fn audit(theme: &Theme) -> AuditReport {
    let mut contrast = Vec::new();
    let mut distinguish = Vec::new();
    let mut issues = Vec::new();

    for rule in &theme.contrast {
        let foreground = resolve_color(theme, &rule.foreground).expect("validated color");
        let background = resolve_color(theme, &rule.background).expect("validated color");
        let ratio = round(contrast_ratio(foreground, background));
        let minimum = rule.min.unwrap_or(theme.settings.min_contrast);
        let passed = ratio + f64::EPSILON >= minimum;
        if !passed {
            issues.push(Issue {
                code: "contrast_below_minimum",
                rule: rule.name.clone(),
                message: format!(
                    "{} on {} has {:.4}:1 contrast; requires {:.4}:1",
                    rule.foreground, rule.background, ratio, minimum
                ),
            });
        }
        contrast.push(ContrastResult {
            rule: rule.name.clone(),
            foreground: rule.foreground.clone(),
            background: rule.background.clone(),
            ratio,
            minimum,
            passed,
        });
    }

    for rule in &theme.distinguish {
        let minimum = rule.min.unwrap_or(theme.settings.min_delta_e);
        for (index, first_name) in rule.colors.iter().enumerate() {
            for second_name in rule.colors.iter().skip(index + 1) {
                let first = resolve_color(theme, first_name).expect("validated color");
                let second = resolve_color(theme, second_name).expect("validated color");
                for vision in &theme.settings.visions {
                    let delta_e = round(oklab_distance(
                        simulate_vision(first, *vision),
                        simulate_vision(second, *vision),
                    ));
                    let passed = delta_e + f64::EPSILON >= minimum;
                    if !passed {
                        issues.push(Issue {
                            code: "colors_indistinguishable",
                            rule: rule.name.clone(),
                            message: format!(
                                "{} and {} have {:.4} OKLab distance under {}; requires {:.4}",
                                first_name, second_name, delta_e, vision, minimum
                            ),
                        });
                    }
                    distinguish.push(DistinguishResult {
                        rule: rule.name.clone(),
                        first: first_name.clone(),
                        second: second_name.clone(),
                        vision: *vision,
                        delta_e,
                        minimum,
                        passed,
                    });
                }
            }
        }
    }

    AuditReport {
        schema: 1,
        passed: issues.is_empty(),
        color_count: theme.colors.len(),
        contrast,
        distinguish,
        issues,
    }
}

/// WCAG 2.x contrast ratio using relative sRGB luminance.
pub fn contrast_ratio(first: Rgb, second: Rgb) -> f64 {
    let first = relative_luminance(first);
    let second = relative_luminance(second);
    (first.max(second) + 0.05) / (first.min(second) + 0.05)
}

fn relative_luminance(color: Rgb) -> f64 {
    let [red, green, blue] = linear_rgb(color);
    0.2126 * red + 0.7152 * green + 0.0722 * blue
}

fn linear_rgb(color: Rgb) -> [f64; 3] {
    [color.red, color.green, color.blue].map(|channel| {
        let value = f64::from(channel) / 255.0;
        if value <= 0.04045 {
            value / 12.92
        } else {
            ((value + 0.055) / 1.055).powf(2.4)
        }
    })
}

fn simulate_vision(color: Rgb, vision: Vision) -> [f64; 3] {
    let rgb = linear_rgb(color);
    let matrix = match vision {
        Vision::Normal => [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
        Vision::Protanopia => [
            [0.152_286, 1.052_583, -0.204_868],
            [0.114_503, 0.786_281, 0.099_216],
            [-0.003_882, -0.048_116, 1.051_998],
        ],
        Vision::Deuteranopia => [
            [0.367_322, 0.860_646, -0.227_968],
            [0.280_085, 0.672_501, 0.047_413],
            [-0.011_820, 0.042_940, 0.968_881],
        ],
        Vision::Tritanopia => [
            [1.255_528, -0.076_749, -0.178_779],
            [-0.078_411, 0.930_809, 0.147_602],
            [0.004_733, 0.691_367, 0.303_900],
        ],
    };
    matrix.map(|row| (row[0] * rgb[0] + row[1] * rgb[1] + row[2] * rgb[2]).clamp(0.0, 1.0))
}

fn oklab_distance(first: [f64; 3], second: [f64; 3]) -> f64 {
    let first = to_oklab(first);
    let second = to_oklab(second);
    ((first[0] - second[0]).powi(2)
        + (first[1] - second[1]).powi(2)
        + (first[2] - second[2]).powi(2))
    .sqrt()
}

fn to_oklab(rgb: [f64; 3]) -> [f64; 3] {
    let l = 0.412_221_470_8 * rgb[0] + 0.536_332_536_3 * rgb[1] + 0.051_445_992_9 * rgb[2];
    let m = 0.211_903_498_2 * rgb[0] + 0.680_699_545_1 * rgb[1] + 0.107_396_956_6 * rgb[2];
    let s = 0.088_302_461_9 * rgb[0] + 0.281_718_837_6 * rgb[1] + 0.629_978_700_5 * rgb[2];
    let (l, m, s) = (l.cbrt(), m.cbrt(), s.cbrt());
    [
        0.210_454_255_3 * l + 0.793_617_785 * m - 0.004_072_046_8 * s,
        1.977_998_495_1 * l - 2.428_592_205 * m + 0.450_593_709_9 * s,
        0.025_904_037_1 * l + 0.782_771_766_2 * m - 0.808_675_766 * s,
    ]
}

fn round(value: f64) -> f64 {
    (value * 10_000.0).round() / 10_000.0
}

#[cfg(test)]
mod tests {
    use super::*;

    fn theme(source: &str) -> Theme {
        parse_theme(source).expect("valid theme")
    }

    #[test]
    fn parses_strict_hex_colors() {
        assert_eq!(
            "#12aBef".parse::<Rgb>().expect("valid hex"),
            Rgb {
                red: 0x12,
                green: 0xab,
                blue: 0xef
            }
        );
        assert!("12abef".parse::<Rgb>().is_err());
        assert!("#fff".parse::<Rgb>().is_err());
    }

    #[test]
    fn black_and_white_have_maximum_contrast() {
        let black = "#000000".parse().expect("black");
        let white = "#ffffff".parse().expect("white");
        assert!((contrast_ratio(black, white) - 21.0).abs() < 1e-12);
    }

    #[test]
    fn reports_low_contrast() {
        let theme = theme(
            r##"
schema = 1
[colors]
text = "#777777"
background = "#888888"
[[contrast]]
name = "body"
foreground = "text"
background = "background"
"##,
        );
        let report = audit(&theme);
        assert!(!report.passed);
        assert_eq!(report.issues[0].code, "contrast_below_minimum");
    }

    #[test]
    fn evaluates_every_pair_and_vision() {
        let theme = theme(
            r##"
schema = 1
[settings]
visions = ["normal", "deuteranopia"]
[colors]
red = "#ff0000"
green = "#00ff00"
blue = "#0000ff"
[[distinguish]]
name = "status"
colors = ["red", "green", "blue"]
min = 0.01
"##,
        );
        let report = audit(&theme);
        assert_eq!(report.distinguish.len(), 6);
        assert!(report.passed);
    }

    #[test]
    fn rejects_missing_references_and_repeated_colors() {
        let missing = r##"
schema = 1
[colors]
black = "#000000"
[[contrast]]
name = "missing"
foreground = "white"
background = "black"
"##;
        assert!(parse_theme(missing).unwrap_err().contains("unknown color"));

        let repeated = r##"
schema = 1
[colors]
red = "#ff0000"
[[distinguish]]
name = "duplicate"
colors = ["red", "red"]
"##;
        assert!(parse_theme(repeated).unwrap_err().contains("repeats color"));
    }

    #[test]
    fn rejects_unknown_fields_and_non_finite_thresholds() {
        let unknown = r##"
schema = 1
surprise = true
[colors]
black = "#000000"
"##;
        assert!(parse_theme(unknown).is_err());

        let zero = r##"
schema = 1
[settings]
min_delta_e = 0.0
[colors]
black = "#000000"
"##;
        assert!(parse_theme(zero).unwrap_err().contains("greater than zero"));
    }
}

/// Command-line adapter shared with the kit.
pub mod cli;
