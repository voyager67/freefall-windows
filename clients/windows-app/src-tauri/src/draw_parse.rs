//! Parser for `x-draw` and `point` overlay commands, converting frame pixel
//! coordinates or `#N` element anchors into screen coordinates for the
//! transparent Windows overlay window.

use freefall_client_core::plan::Mapping;
use freefall_protocol::AxElement;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OverlayDrawCommand {
    pub kind: String, // box, circle, ellipse, line, arrow, stroke, step, label, card, text, pen, marker, erase, clear, answer, point
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
    pub keep: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub width: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub speed: Option<f64>,
    pub straight: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub step_num: Option<i64>,
    /// Screen-space geometry `[x, y, w, h]` or `[x1, y1, x2, y2]` or `[x, y, r]` or points list.
    pub nums: Vec<f64>,
}

fn map_xy(x: f64, y: f64, mapping: Option<Mapping>) -> (f64, f64) {
    let Some(m) = mapping else {
        return (x, y);
    };
    let fw = m.frame[0].max(1) as f64;
    let fh = m.frame[1].max(1) as f64;
    let sx = m.region[0] + (x / fw) * m.region[2];
    let sy = m.region[1] + (y / fh) * m.region[3];
    (sx, sy)
}

fn map_wh(w: f64, h: f64, mapping: Option<Mapping>) -> (f64, f64) {
    let Some(m) = mapping else {
        return (w, h);
    };
    let fw = m.frame[0].max(1) as f64;
    let fh = m.frame[1].max(1) as f64;
    ((w / fw) * m.region[2], (h / fh) * m.region[3])
}

/// Tokenize a draw command line while preserving quoted strings.
fn tokenize(raw: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut in_quotes = false;
    let mut escape = false;
    for ch in raw.trim().chars() {
        if escape {
            match ch {
                'n' => cur.push('\n'),
                't' => cur.push('\t'),
                other => cur.push(other),
            }
            escape = false;
            continue;
        }
        if ch == '\\' && in_quotes {
            escape = true;
            continue;
        }
        if ch == '"' {
            in_quotes = !in_quotes;
            if !in_quotes {
                out.push(format!("\"{cur}\""));
                cur.clear();
            }
            continue;
        }
        if ch.is_whitespace() && !in_quotes {
            if !cur.is_empty() {
                out.push(std::mem::take(&mut cur));
            }
        } else {
            cur.push(ch);
        }
    }
    if !cur.is_empty() {
        out.push(cur);
    }
    out
}

pub fn parse_draw_line(
    raw: &str,
    mapping: Option<Mapping>,
    element: Option<&AxElement>,
) -> Result<OverlayDrawCommand, String> {
    let tokens = tokenize(raw);
    let Some(first) = tokens.first() else {
        return Err("empty draw line".into());
    };
    let kind = match first.to_ascii_lowercase().as_str() {
        "rect" | "rectangle" | "highlight" => "box",
        "oval" => "ellipse",
        "polyline" => "stroke",
        "highlighter" => "marker",
        "badge" => "step",
        "eraser" => "erase",
        "callout" => "card",
        other => other,
    }
    .to_string();

    let mut id = None;
    let mut color = None;
    let mut keep = false;
    let mut width = None;
    let mut speed = None;
    let mut straight = false;
    let mut text = None;
    let mut nums = Vec::new();

    const NAMED_COLORS: &[&str] = &[
        "red", "orange", "yellow", "green", "mint", "teal", "cyan", "blue", "indigo", "purple",
        "pink", "brown", "gray", "white", "black",
    ];

    for tok in tokens.iter().skip(1) {
        if tok.starts_with('"') && tok.ends_with('"') && tok.len() >= 2 {
            text = Some(tok[1..tok.len() - 1].to_string());
        } else if let Some(rest) = tok.strip_prefix('@') {
            id = Some(rest.to_string());
        } else if tok.eq_ignore_ascii_case("keep") {
            keep = true;
        } else if tok.eq_ignore_ascii_case("straight") {
            straight = true;
        } else if let Some(c) = tok.strip_prefix("color=") {
            color = Some(c.to_string());
        } else if let Some(w) = tok.strip_prefix("width=") {
            width = w.parse::<f64>().ok();
        } else if let Some(sp) = tok.strip_prefix("speed=") {
            speed = match sp {
                "slow" => Some(180.0),
                "normal" => Some(500.0),
                "fast" => Some(1600.0),
                other => other.parse::<f64>().ok(),
            };
        } else if tok.starts_with("icon=") || tok.starts_with('#') {
            // `#N` element reference is resolved via `element` below.
        } else if NAMED_COLORS.contains(&tok.to_ascii_lowercase().as_str()) {
            color = Some(tok.to_ascii_lowercase());
        } else if let Ok(n) = tok.trim_end_matches(',').parse::<f64>() {
            nums.push(n);
        }
    }

    let mut step_num = None;
    if kind == "step" && !nums.is_empty() {
        step_num = Some(nums.remove(0) as i64);
    }

    // Resolve `#N` element rect if no explicit coordinates were provided.
    if nums.is_empty()
        && let Some(el) = element
    {
        let (x, y) = map_xy(el.x as f64, el.y as f64, mapping);
        let (w, h) = map_wh(el.w as f64, el.h as f64, mapping);
        match kind.as_str() {
            "circle" => {
                let r = (w.max(h) / 2.0).max(16.0);
                nums = vec![x + w / 2.0, y + h / 2.0, r];
            }
            "arrow" => {
                nums = vec![x + w / 2.0 - 90.0, y + h / 2.0 - 60.0, x + w / 2.0, y + h / 2.0];
            }
            "step" | "label" | "card" | "answer" | "point" => {
                nums = vec![x + w / 2.0, y + h / 2.0];
            }
            _ => {
                nums = vec![x, y, w, h];
            }
        }
    } else if !nums.is_empty() {
        // Map frame coordinates into screen space depending on shape geometry.
        match kind.as_str() {
            "box" | "ellipse" | "erase" if nums.len() >= 4 => {
                let (x, y) = map_xy(nums[0], nums[1], mapping);
                let (w, h) = map_wh(nums[2], nums[3], mapping);
                nums = vec![x, y, w, h];
            }
            "circle" if nums.len() >= 3 => {
                let (x, y) = map_xy(nums[0], nums[1], mapping);
                let (r, _) = map_wh(nums[2], nums[2], mapping);
                nums = vec![x, y, r];
            }
            "line" | "arrow" if nums.len() >= 4 => {
                let (x1, y1) = map_xy(nums[0], nums[1], mapping);
                let (x2, y2) = map_xy(nums[2], nums[3], mapping);
                nums = vec![x1, y1, x2, y2];
            }
            "stroke" => {
                let mut mapped = Vec::with_capacity(nums.len());
                for pair in nums.chunks_exact(2) {
                    let (x, y) = map_xy(pair[0], pair[1], mapping);
                    mapped.push(x);
                    mapped.push(y);
                }
                nums = mapped;
            }
            "pen" | "marker" if nums.len() >= 2 => {
                let mut mapped = Vec::with_capacity(nums.len());
                let (x0, y0) = map_xy(nums[0], nums[1], mapping);
                mapped.push(x0);
                mapped.push(y0);
                for pair in nums[2..].chunks_exact(2) {
                    let (dx, dy) = map_wh(pair[0], pair[1], mapping);
                    mapped.push(dx);
                    mapped.push(dy);
                }
                nums = mapped;
            }
            _ if nums.len() >= 2 => {
                let (x, y) = map_xy(nums[0], nums[1], mapping);
                nums[0] = x;
                nums[1] = y;
            }
            _ => {}
        }
    }

    Ok(OverlayDrawCommand {
        kind,
        id,
        color,
        keep,
        width,
        speed,
        straight,
        text,
        step_num,
        nums,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_shapes_options_and_element_anchors() {
        let m = Mapping {
            region: [0.0, 0.0, 1920.0, 1080.0],
            frame: [960, 540],
        };
        let cmd = parse_draw_line(r#"box 10 20 100 50 "Click here" @b1 color=blue keep width=4"#, Some(m), None).unwrap();
        assert_eq!(cmd.kind, "box");
        assert_eq!(cmd.id.as_deref(), Some("b1"));
        assert_eq!(cmd.color.as_deref(), Some("blue"));
        assert!(cmd.keep);
        assert_eq!(cmd.width, Some(4.0));
        assert_eq!(cmd.text.as_deref(), Some("Click here"));
        assert_eq!(cmd.nums, vec![20.0, 40.0, 200.0, 100.0]);

        let el = AxElement {
            n: Some(3),
            role: "button".into(),
            x: 100,
            y: 200,
            w: 80,
            h: 40,
            ..Default::default()
        };
        let anchored = parse_draw_line(r#"circle #3 color=orange"#, Some(m), Some(&el)).unwrap();
        assert_eq!(anchored.kind, "circle");
        assert_eq!(anchored.nums.len(), 3);
        assert_eq!(anchored.nums[0], 280.0);
        assert_eq!(anchored.nums[1], 440.0);
    }
}
