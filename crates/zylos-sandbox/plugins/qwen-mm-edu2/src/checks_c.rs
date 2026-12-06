//! Porte em Rust de QwenLM/Qwen-MM-Plugins (Apache-2.0, commit eea01615). Este arquivo foi
//! modificado: reescrito em Rust para o zylos (F39.109).
use crate::dist::*;
use crate::py::*;
use serde_json::{json, Map, Value};
use std::collections::HashMap;

const POS_TOL: f64 = 1.0;
const RATIO_TOL: f64 = 0.02;

fn dist_pt(p1: (f64, f64), p2: (f64, f64)) -> f64 {
    ((p1.0 - p2.0).powi(2) + (p1.1 - p2.1).powi(2)).sqrt()
}

fn vec_sub(a: (f64, f64), b: (f64, f64)) -> (f64, f64) {
    (b.0 - a.0, b.1 - a.1)
}

fn dot(v1: (f64, f64), v2: (f64, f64)) -> f64 {
    v1.0 * v2.0 + v1.1 * v2.1
}

fn cross(v1: (f64, f64), v2: (f64, f64)) -> f64 {
    v1.0 * v2.1 - v1.1 * v2.0
}

fn vlength(v: (f64, f64)) -> f64 {
    (v.0.powi(2) + v.1.powi(2)).sqrt()
}

fn check_parallel(pts: &HashMap<String, (f64, f64)>, args: &[&str]) -> (bool, String) {
    let (p1, p2, p3, p4) = (args[0], args[1], args[2], args[3]);
    let v1 = vec_sub(*pts.get(p1).unwrap(), *pts.get(p2).unwrap());
    let v2 = vec_sub(*pts.get(p3).unwrap(), *pts.get(p4).unwrap());
    let len1 = vlength(v1);
    let len2 = vlength(v2);
    if len1 < 1e-9 || len2 < 1e-9 {
        return (false, "degenerate zero-length vector".to_string());
    }
    let sin_angle = cross(v1, v2).abs() / (len1 * len2);
    let deviation = sin_angle * len1.max(len2);
    let ok = deviation < POS_TOL;
    (
        ok,
        format!(
            "max endpoint deviation = {:.2}px (limit {})",
            deviation,
            repr_float(POS_TOL)
        ),
    )
}

fn check_perpendicular(pts: &HashMap<String, (f64, f64)>, args: &[&str]) -> (bool, String) {
    let (p1, p2, p3, p4) = (args[0], args[1], args[2], args[3]);
    let v1 = vec_sub(*pts.get(p1).unwrap(), *pts.get(p2).unwrap());
    let v2 = vec_sub(*pts.get(p3).unwrap(), *pts.get(p4).unwrap());
    let len1 = vlength(v1);
    let len2 = vlength(v2);
    if len1 < 1e-9 || len2 < 1e-9 {
        return (false, "degenerate zero-length vector".to_string());
    }
    let cos_angle = dot(v1, v2).abs() / (len1 * len2);
    let deviation = cos_angle * len1.max(len2);
    let ok = deviation < POS_TOL;
    (
        ok,
        format!(
            "max endpoint deviation = {:.2}px (limit {})",
            deviation,
            repr_float(POS_TOL)
        ),
    )
}

fn check_midpoint(pts: &HashMap<String, (f64, f64)>, args: &[&str]) -> (bool, String) {
    let (m, p1, p2) = (args[0], args[1], args[2]);
    let pm = *pts.get(m).unwrap();
    let pp1 = *pts.get(p1).unwrap();
    let pp2 = *pts.get(p2).unwrap();
    let expected = ((pp1.0 + pp2.0) / 2.0, (pp1.1 + pp2.1) / 2.0);
    let d = dist_pt(pm, expected);
    let ok = d < POS_TOL;
    (
        ok,
        format!(
            "|{} - midpoint({},{})| = {:.2}px (limit {})",
            m,
            p1,
            p2,
            d,
            repr_float(POS_TOL)
        ),
    )
}

fn check_on_line(pts: &HashMap<String, (f64, f64)>, args: &[&str]) -> (bool, String) {
    let (p, l1, l2) = (args[0], args[1], args[2]);
    let v_line = vec_sub(*pts.get(l1).unwrap(), *pts.get(l2).unwrap());
    let v_point = vec_sub(*pts.get(l1).unwrap(), *pts.get(p).unwrap());
    let line_len = vlength(v_line);
    if line_len < 1e-9 {
        return (false, format!("degenerate line ({} == {})", l1, l2));
    }
    let d = cross(v_line, v_point).abs() / line_len;
    let ok = d < POS_TOL;
    (
        ok,
        format!(
            "dist({} to line {}{}) = {:.2}px (limit {})",
            p,
            l1,
            l2,
            d,
            repr_float(POS_TOL)
        ),
    )
}

fn check_on_segment(pts: &HashMap<String, (f64, f64)>, args: &[&str]) -> (bool, String) {
    let (ok_line, detail_line) = check_on_line(pts, args);
    if !ok_line {
        return (false, detail_line);
    }
    let (p, l1, l2) = (args[0], args[1], args[2]);
    let v_line = vec_sub(*pts.get(l1).unwrap(), *pts.get(l2).unwrap());
    let v_point = vec_sub(*pts.get(l1).unwrap(), *pts.get(p).unwrap());
    let line_len_sq = dot(v_line, v_line);
    let t = dot(v_point, v_line) / line_len_sq;
    let margin = POS_TOL / line_len_sq.sqrt();
    let ok = -margin <= t && t <= 1.0 + margin;
    (
        ok,
        format!("t = {:.4} (expected 0..1, margin {:.4})", t, margin),
    )
}

fn check_intersection(pts: &HashMap<String, (f64, f64)>, args: &[&str]) -> (bool, String) {
    let (i, l1, l2, l3, l4) = (args[0], args[1], args[2], args[3], args[4]);
    let d1 = vec_sub(*pts.get(l1).unwrap(), *pts.get(l2).unwrap());
    let d2 = vec_sub(*pts.get(l3).unwrap(), *pts.get(l4).unwrap());
    let denom = cross(d1, d2);
    if denom.abs() < 1e-9 {
        return (
            false,
            format!(
                "lines {}{} and {}{} are parallel (no intersection)",
                l1, l2, l3, l4
            ),
        );
    }
    let diff = vec_sub(*pts.get(l1).unwrap(), *pts.get(l3).unwrap());
    let t = cross(diff, d2) / denom;
    let expected = (
        pts.get(l1).unwrap().0 + t * d1.0,
        pts.get(l1).unwrap().1 + t * d1.1,
    );
    let pi = *pts.get(i).unwrap();
    let d = dist_pt(pi, expected);
    let ok = d < POS_TOL;
    (
        ok,
        format!(
            "|{} - computed intersection| = {:.2}px (limit {}), expected ({:.1}, {:.1}), got ({:.1}, {:.1})",
            i, d, repr_float(POS_TOL), expected.0, expected.1, pi.0, pi.1
        ),
    )
}

fn parse_seg(s: &str) -> Option<(String, String)> {
    // RE_SEG.match: \|([A-Z][A-Z0-9'\u{2081}\u{2082}\u{2083}]*)([A-Z][A-Z0-9'\u{2081}\u{2082}\u{2083}]*)\| ancorado só no início;
    // o crate regex segue a mesma prioridade do backtracking do Python.
    let re = regex::Regex::new(
        r"^\|([A-Z][A-Z0-9'\x{2081}\x{2082}\x{2083}]*)([A-Z][A-Z0-9'\x{2081}\x{2082}\x{2083}]*)\|",
    )
    .expect("regex fixa");
    let c = re.captures(s)?;
    Some((
        c.get(1)?.as_str().to_string(),
        c.get(2)?.as_str().to_string(),
    ))
}

fn check_ratio(pts: &HashMap<String, (f64, f64)>, args: &[&str]) -> (bool, String) {
    let seg1 = args[0];
    let seg2 = args[1];
    let r_str = args[2];

    let (p1, p2) = match parse_seg(seg1) {
        Some(x) => x,
        None => {
            return (
                false,
                format!("cannot parse segment notation: {}, {}", seg1, seg2),
            )
        }
    };
    let (p3, p4) = match parse_seg(seg2) {
        Some(x) => x,
        None => {
            return (
                false,
                format!("cannot parse segment notation: {}, {}", seg1, seg2),
            )
        }
    };

    for name in [&p1, &p2, &p3, &p4] {
        if !pts.contains_key(name.as_str()) {
            return (
                false,
                format!("point '{}' in segment not defined in POINTS", name),
            );
        }
    }

    let r_expected: f64 = match float_de_str(r_str) {
        Ok(v) => v,
        Err(_) => return (false, format!("cannot parse ratio value: {}", r_str)),
    };

    let d1 = dist_pt(*pts.get(&p1).unwrap(), *pts.get(&p2).unwrap());
    let d2 = dist_pt(*pts.get(&p3).unwrap(), *pts.get(&p4).unwrap());

    if d2 < 1e-9 {
        return (false, "denominator segment has zero length".to_string());
    }

    let r_actual = d1 / d2;
    let rel_err = if r_expected == 0.0 {
        r_actual.abs()
    } else {
        (r_actual - r_expected).abs() / r_expected.abs()
    };

    let ok = rel_err < RATIO_TOL;
    (
        ok,
        format!(
            "|{}{}|/|{}{}| = {:.1}/{:.1} = {:.4} (expected {}, err {:.4}, limit {})",
            p1,
            p2,
            p3,
            p4,
            d1,
            d2,
            r_actual,
            repr_float(r_expected),
            rel_err,
            repr_float(RATIO_TOL)
        ),
    )
}

fn check_collinear(pts: &HashMap<String, (f64, f64)>, args: &[&str]) -> (bool, String) {
    let (p1, p2, p3) = (args[0], args[1], args[2]);
    let v1 = vec_sub(*pts.get(p1).unwrap(), *pts.get(p2).unwrap());
    let v2 = vec_sub(*pts.get(p1).unwrap(), *pts.get(p3).unwrap());
    let area2 = cross(v1, v2).abs();
    let max_side = vlength(v1)
        .max(vlength(v2))
        .max(dist_pt(*pts.get(p2).unwrap(), *pts.get(p3).unwrap()));
    if max_side < 1e-9 {
        return (true, "all three points coincide".to_string());
    }
    let h = area2 / max_side;
    let ok = h < POS_TOL;
    (
        ok,
        format!(
            "height from longest side = {:.2}px (limit {})",
            h,
            repr_float(POS_TOL)
        ),
    )
}

fn is_geometry_scene(txt: &str) -> Vec<String> {
    // RE_SVG_BLOCK (re.S | re.I) e RE_GEO_LABEL (sem re.I; o \s do Python inclui \x1c-\x1f).
    let re_svg = regex::Regex::new(r"(?si)<svg\b[^>]*>(.*?)</svg>").expect("regex fixa");
    let re_label = regex::Regex::new(
        r"<text\b[^>]*>[\s\x1c-\x1f]*([A-Z][A-Z0-9'\x{2081}\x{2082}\x{2083}]?)[\s\x1c-\x1f]*</text>",
    )
    .expect("regex fixa");
    let mut all_labels = std::collections::BTreeSet::new();
    for svg in re_svg.captures_iter(txt) {
        let conteudo = svg.get(1).map(|g| g.as_str()).unwrap_or("");
        let labels: std::collections::BTreeSet<String> = re_label
            .captures_iter(conteudo)
            .filter_map(|c| c.get(1).map(|g| g.as_str().to_string()))
            .collect();
        if labels.len() >= 3 {
            all_labels.extend(labels);
        }
    }
    all_labels.into_iter().collect()
}

struct Fail {
    line: usize,
    msg: String,
    detail: String,
}

fn verify_geometry(path_display: &str, txt: &str, labels: &[String]) -> Vec<Fail> {
    let mut fails = Vec::new();

    // RE_GEO_BLOCK: <!--\s*GEOMETRY\s+VERIFICATION\s*\n(.*?)--> com re.S. O crate regex usa a
    // mesma prioridade do backtracking do Python (o \s* devolve o \n). \s do Python inclui \x1c-\x1f.
    let re_bloco = regex::Regex::new(
        r"(?s)<!--[\s\x1c-\x1f]*GEOMETRY[\s\x1c-\x1f]+VERIFICATION[\s\x1c-\x1f]*\n(.*?)-->",
    )
    .expect("regex fixa");
    let (block_text_opt, block_start_byte) = match re_bloco.captures(txt) {
        Some(c) => (
            c.get(1).map(|g| g.as_str()),
            c.get(0).map(|g| g.start()).unwrap_or(0),
        ),
        None => (None, 0),
    };

    let block_text = match block_text_opt {
        Some(t) => t,
        None => {
            let sorted_labels: Vec<&str> = labels.iter().map(|s| s.as_str()).collect();
            fails.push(Fail {
                line: 0,
                msg: format!(
                    "MISSING GEOMETRY VERIFICATION \u{2014} geometry SVG detected (labels: {}) but no <!-- GEOMETRY VERIFICATION --> block found.",
                    sorted_labels.join(", ")
                ),
                detail: "Add a GEOMETRY VERIFICATION block above the SVG with POINTS and ASSERTs. See step-5-build-components.md 'Geometry Coordinate Accuracy'.".to_string(),
            });
            return fails;
        }
    };

    let block_start_line = linha_de(txt, block_start_byte);

    // RE_POINTS_LINE: ^\s*POINTS:\s*(.+)$ com re.M | re.I
    let mut points_map: HashMap<String, (f64, f64)> = HashMap::new();
    let mut found_points = false;

    for line in block_text.lines() {
        let trimmed = strip(line);
        let lower = trimmed.to_lowercase();
        if lower.starts_with("points:") {
            let after_colon = &trimmed[7..]; // "POINTS:".len() == 7
            let val = strip(after_colon);
            found_points = true;

            // Parse pontos: NAME = (x, y)
            // RE_POINT: ([A-Z][A-Z0-9'\u{2081}\u{2082}\u{2083}]*)\s*=\s*\(\s*(-?[\d.]+)\s*,\s*(-?[\d.]+)\s*\)
            let mut p_search = 0;
            let val_bytes = val.as_bytes();
            while p_search < val.len() {
                // Tentar encontrar nome
                let remaining = &val[p_search..];
                let rchars: Vec<char> = remaining.chars().collect();
                if rchars.is_empty() || !rchars[0].is_ascii_uppercase() {
                    p_search += 1;
                    continue;
                }
                let mut name_end = 1;
                while name_end < rchars.len() {
                    let c = rchars[name_end];
                    if c.is_ascii_uppercase()
                        || c.is_ascii_digit()
                        || c == '\''
                        || c == '\u{2081}'
                        || c == '\u{2082}'
                        || c == '\u{2083}'
                    {
                        name_end += 1;
                    } else {
                        break;
                    }
                }
                let name: String = rchars[..name_end].iter().collect();
                let after_name_byte = p_search + name.len();

                // \s*=\s*\(
                let rest_after_name = &val[after_name_byte..];
                let mut rp = 0;
                let rab = rest_after_name.as_bytes();
                while rp < rab.len() && e_espaco_python(rab[rp] as char) {
                    rp += 1;
                }
                if rp >= rab.len() || rab[rp] != b'=' {
                    p_search = after_name_byte + 1;
                    continue;
                }
                rp += 1;
                while rp < rab.len() && e_espaco_python(rab[rp] as char) {
                    rp += 1;
                }
                if rp >= rab.len() || rab[rp] != b'(' {
                    p_search = after_name_byte + 1;
                    continue;
                }
                rp += 1;

                // -?[\d.]+
                while rp < rab.len() && e_espaco_python(rab[rp] as char) {
                    rp += 1;
                }
                let num_start = rp;
                if rp < rab.len() && rab[rp] == b'-' {
                    rp += 1;
                }
                while rp < rab.len() && (rab[rp].is_ascii_digit() || rab[rp] == b'.') {
                    rp += 1;
                }
                if rp == num_start || (rp == num_start + 1 && rab[num_start] == b'-') {
                    p_search = after_name_byte + 1;
                    continue;
                }
                let x_str = &rest_after_name[num_start..rp];
                // Correção: não consumir o ')' aqui, ele é tratado após a vírgula

                // \s*,\s*
                while rp < rab.len() && e_espaco_python(rab[rp] as char) {
                    rp += 1;
                }
                if rp >= rab.len() || rab[rp] != b',' {
                    p_search = after_name_byte + 1;
                    continue;
                }
                rp += 1;
                while rp < rab.len() && e_espaco_python(rab[rp] as char) {
                    rp += 1;
                }
                // Correção: garantir que estamos lendo dentro dos limites antes de prosseguir

                // -?[\d.]+
                let num2_start = rp;
                if rp < rab.len() && rab[rp] == b'-' {
                    rp += 1;
                }
                while rp < rab.len() && (rab[rp].is_ascii_digit() || rab[rp] == b'.') {
                    rp += 1;
                }
                if rp == num2_start || (rp == num2_start + 1 && rab[num2_start] == b'-') {
                    p_search = after_name_byte + 1;
                    continue;
                }
                let y_str = &rest_after_name[num2_start..rp];
                // Correção: ajustar p_search corretamente para evitar loop infinito ou skip

                // \s*\)
                while rp < rab.len() && e_espaco_python(rab[rp] as char) {
                    rp += 1;
                }
                if rp >= rab.len() || rab[rp] != b')' {
                    p_search = after_name_byte + 1;
                    continue;
                }
                rp += 1; // Consumir ')'

                if let (Ok(x), Ok(y)) = (float_de_str(x_str), float_de_str(y_str)) {
                    points_map.insert(name.clone(), (x, y));
                }

                p_search = after_name_byte + rp;
            }
            break;
        }
    }

    if !found_points {
        fails.push(Fail {
            line: block_start_line,
            msg: "PARSE ERROR: no POINTS line in GEOMETRY VERIFICATION block".to_string(),
            detail: String::new(),
        });
        return fails;
    }

    if points_map.len() < 3 {
        fails.push(Fail {
            line: block_start_line,
            msg: format!(
                "PARSE ERROR: POINTS line defines only {} point(s) (need >= 3)",
                points_map.len()
            ),
            detail: String::new(),
        });
        return fails;
    }

    // Processar ASSERT lines
    let mut assert_count = 0;
    let mut line_offset_in_block = 0usize;
    for line in block_text.lines() {
        let trimmed = strip(line);
        let lower = trimmed.to_lowercase();
        if !lower.starts_with("assert") {
            line_offset_in_block += 1;
            continue;
        }
        // Verificar que após "assert" vem espaço ou fim
        if trimmed.len() > 6 {
            let after_assert = trimmed.as_bytes()[6];
            if !e_espaco_python(after_assert as char) {
                line_offset_in_block += 1;
                continue;
            }
        }

        assert_count += 1;
        let line_no = block_start_line + line_offset_in_block;

        let content = strip(&trimmed[6..]);
        let tokens: Vec<&str> = content.split_whitespace().collect();

        if tokens.is_empty() {
            fails.push(Fail {
                line: line_no,
                msg: "PARSE ERROR: empty ASSERT".to_string(),
                detail: String::new(),
            });
            continue;
        }

        let atype = tokens[0].to_lowercase();
        let args = &tokens[1..];

        let (expected_argc, handler_fn): (
            usize,
            fn(&HashMap<String, (f64, f64)>, &[&str]) -> (bool, String),
        ) = match atype.as_str() {
            "parallel" => (4, check_parallel),
            "perpendicular" => (4, check_perpendicular),
            "midpoint" => (3, check_midpoint),
            "on_line" => (3, check_on_line),
            "on_segment" => (3, check_on_segment),
            "intersection" => (5, check_intersection),
            "ratio" => (3, check_ratio),
            "collinear" => (3, check_collinear),
            _ => {
                let mut valid_types: Vec<&str> = vec![
                    "collinear",
                    "intersection",
                    "midpoint",
                    "on_line",
                    "on_segment",
                    "parallel",
                    "perpendicular",
                    "ratio",
                ];
                valid_types.sort();
                fails.push(Fail {
                    line: line_no,
                    msg: format!("PARSE ERROR: unknown assertion type '{}'", atype),
                    detail: format!("Valid types: {}", valid_types.join(", ")),
                });
                continue;
            }
        };

        if args.len() != expected_argc {
            fails.push(Fail {
                line: line_no,
                msg: format!(
                    "PARSE ERROR: {} expects {} args, got {}: {}",
                    atype,
                    expected_argc,
                    args.len(),
                    args.join(" ")
                ),
                detail: String::new(),
            });
            continue;
        }

        if atype == "ratio" {
            let mut parse_ok = true;
            for seg_token in &args[..2] {
                if parse_seg(seg_token).is_none() {
                    fails.push(Fail {
                        line: line_no,
                        msg: format!(
                            "PARSE ERROR: cannot parse segment '{}' (expected |XY| format)",
                            seg_token
                        ),
                        detail: String::new(),
                    });
                    parse_ok = false;
                    break;
                }
                if let Some((p1, p2)) = parse_seg(seg_token) {
                    if !points_map.contains_key(&p1) {
                        fails.push(Fail {
                            line: line_no,
                            msg: format!(
                                "PARSE ERROR: point '{}' in segment '{}' not in POINTS",
                                p1, seg_token
                            ),
                            detail: String::new(),
                        });
                        parse_ok = false;
                    }
                    if !points_map.contains_key(&p2) {
                        fails.push(Fail {
                            line: line_no,
                            msg: format!(
                                "PARSE ERROR: point '{}' in segment '{}' not in POINTS",
                                p2, seg_token
                            ),
                            detail: String::new(),
                        });
                        parse_ok = false;
                    }
                }
            }
            if !parse_ok {
                continue;
            }
            let (ok, detail) = handler_fn(&points_map, args);
            if !ok {
                fails.push(Fail {
                    line: line_no,
                    msg: format!("FAILED: {} {}", atype, args.join(" ")),
                    detail,
                });
            }
        } else {
            let missing: Vec<&str> = args
                .iter()
                .filter(|a| !points_map.contains_key(**a))
                .cloned()
                .collect();
            if !missing.is_empty() {
                fails.push(Fail {
                    line: line_no,
                    msg: format!(
                        "PARSE ERROR: point(s) {} in ASSERT {} not defined in POINTS",
                        missing.join(", "),
                        atype
                    ),
                    detail: String::new(),
                });
                continue;
            }
            let (ok, detail) = handler_fn(&points_map, args);
            if !ok {
                fails.push(Fail {
                    line: line_no,
                    msg: format!("FAILED: {} {}", atype, args.join(" ")),
                    detail,
                });
            }
        }
    }

    if assert_count == 0 {
        fails.push(Fail {
            line: block_start_line,
            msg: "GEOMETRY VERIFICATION block has no ASSERT lines \u{2014} add at least one constraint".to_string(),
            detail: String::new(),
        });
    }

    fails
}

pub fn check_geometry_verification(d: &Map<String, Value>) -> Result<Value, PyErr> {
    let dist = Dist::de(d)?;
    let files = dist.composicoes();

    if files.is_empty() {
        // O Python imprime erro no stderr e retorna 1; stdout fica vazio
        return Ok(json!({"saida": "", "codigo": 1}));
    }

    let mut saida = String::new();
    let mut total_fails: usize = 0;
    let mut geo_files: usize = 0;

    for rel in &files {
        let txt = match dist.ler(rel) {
            Some(t) => t,
            None => continue,
        };

        let labels = is_geometry_scene(&txt);
        if labels.is_empty() {
            continue;
        }

        geo_files += 1;
        let path_display = mostrar(rel);
        let fails = verify_geometry(&path_display, &txt, &labels);

        for f in &fails {
            total_fails += 1;
            saida.push_str(&format!("{}:{}: {}\n", path_display, f.line, f.msg));
            if !f.detail.is_empty() {
                saida.push_str(&format!("    {}\n", f.detail));
            }
        }
    }

    if total_fails > 0 {
        saida.push_str(&format!(
            "\nFAIL: {} geometry verification failure(s) across {} file(s).\n",
            total_fails, geo_files
        ));
        saida.push_str("FIX: recompute coordinates from the problem's mathematical constraints.\n");
        saida.push_str("     Update the <!-- GEOMETRY VERIFICATION --> block with correct POINTS and ASSERTs.\n");
        saida.push_str("     See step-5-build-components.md 'Geometry Coordinate Accuracy'.\n");
        Ok(json!({"saida": saida, "codigo": 1}))
    } else if geo_files > 0 {
        saida.push_str(&format!(
            "OK: {} geometry scene(s) verified \u{2014} all assertions passed.\n",
            geo_files
        ));
        Ok(json!({"saida": saida, "codigo": 0}))
    } else {
        saida.push_str("OK: no geometry scenes detected \u{2014} nothing to verify.\n");
        Ok(json!({"saida": saida, "codigo": 0}))
    }
}
