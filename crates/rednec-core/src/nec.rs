//! Legacy `.nec` card deck parser and exporter (NEC-2 / 4NEC2 / EZNEC / NEC-4).

use num_complex::Complex64;

use crate::error::CoreError;
use crate::expr::{ExprValue, Variable};
use crate::geometry::{ExprVec3, GeometryCommand, Vec3};
use crate::mesh::SurfacePatch;
use crate::project::{
    Excitation, FrequencySpec, GroundModel, InsulatedSheath, Load, Project, TransmissionLine,
    TwoPortNetwork, SCHEMA_VERSION,
};

/// Parses a NEC-2 / 4NEC2 / EZNEC / NEC-4 card deck string into a [`Project`].
pub fn parse_nec(input: &str) -> Result<Project, CoreError> {
    let mut project = Project {
        schema_version: SCHEMA_VERSION,
        ..Project::default()
    };

    let mut in_comments = true;
    let mut first_comment_set = false;

    for (idx, raw_line) in input.lines().enumerate() {
        let line_no = idx + 1;
        let trimmed = raw_line.trim();
        if trimmed.is_empty() || trimmed.starts_with('\'') || trimmed.starts_with('!') {
            continue;
        }

        let (card, rest) = split_card_mnemonic(trimmed);
        let card_upper = card.to_ascii_uppercase();

        if card_upper == "CM" {
            let comment = rest.trim().to_string();
            if !first_comment_set && !comment.is_empty() {
                project.name = comment.clone();
                first_comment_set = true;
            }
            project.comments.push(comment);
            continue;
        }
        if card_upper == "CE" {
            let comment = rest.trim().to_string();
            if !comment.is_empty() {
                if !first_comment_set {
                    project.name = comment.clone();
                    first_comment_set = true;
                }
                project.comments.push(comment);
            }
            in_comments = false;
            continue;
        }
        if in_comments && !is_known_card(&card_upper) {
            project.comments.push(trimmed.to_string());
            continue;
        }
        in_comments = false;

        // Strip inline comments starting with '!' or '''
        let clean_rest = strip_inline_comment(rest);

        match card_upper.as_str() {
            "SY" => parse_sy_card(clean_rest, line_no, &mut project)?,
            "GW" => {
                let fields = split_fields(clean_rest);
                if fields.len() < 9 {
                    return Err(nec_err(line_no, "GW card requires 9 fields"));
                }
                let tag = parse_u32(fields[0], line_no, "GW tag")?;
                let segments = parse_usize(fields[1], line_no, "GW segments")?;
                let start = ExprVec3::new(
                    parse_expr_val(fields[2]),
                    parse_expr_val(fields[3]),
                    parse_expr_val(fields[4]),
                );
                let end = ExprVec3::new(
                    parse_expr_val(fields[5]),
                    parse_expr_val(fields[6]),
                    parse_expr_val(fields[7]),
                );
                let radius = parse_expr_val(fields[8]);
                project.geometry.push(GeometryCommand::Wire {
                    tag,
                    segments,
                    start,
                    end,
                    radius,
                    length_ratio: None,
                    radius_ratio: None,
                });
            }
            "GC" => {
                let fields = split_fields(clean_rest);
                if fields.len() < 5 {
                    return Err(nec_err(line_no, "GC card requires 5 fields"));
                }
                let rdel = parse_expr_val(fields[2]);
                let rad1 = parse_expr_val(fields[3]);
                let rad2 = parse_expr_val(fields[4]);
                if let Some(GeometryCommand::Wire {
                    segments,
                    radius,
                    length_ratio,
                    radius_ratio,
                    ..
                }) = project.geometry.last_mut()
                {
                    *length_ratio = Some(rdel);
                    *radius = rad1.clone();
                    if let (ExprValue::Number(r1), ExprValue::Number(r2)) = (rad1, rad2) {
                        if r1 > 0.0 && r2 > 0.0 && *segments > 1 {
                            let ratio = (r2 / r1).powf(1.0 / ((*segments - 1) as f64));
                            *radius_ratio = Some(ExprValue::Number(ratio));
                        }
                    }
                } else {
                    return Err(nec_err(line_no, "GC card must immediately follow GW card"));
                }
            }
            "GA" => {
                let fields = split_fields(clean_rest);
                if fields.len() < 6 {
                    return Err(nec_err(line_no, "GA card requires 6 fields"));
                }
                project.geometry.push(GeometryCommand::Arc {
                    tag: parse_u32(fields[0], line_no, "GA tag")?,
                    segments: parse_usize(fields[1], line_no, "GA segments")?,
                    arc_radius: parse_expr_val(fields[2]),
                    start_angle_deg: parse_expr_val(fields[3]),
                    end_angle_deg: parse_expr_val(fields[4]),
                    wire_radius: parse_expr_val(fields[5]),
                });
            }
            "GH" => {
                let fields = split_fields(clean_rest);
                if fields.len() < 9 {
                    return Err(nec_err(line_no, "GH card requires 9 fields"));
                }
                project.geometry.push(GeometryCommand::Helix {
                    tag: parse_u32(fields[0], line_no, "GH tag")?,
                    segments: parse_usize(fields[1], line_no, "GH segments")?,
                    spacing: parse_expr_val(fields[2]),
                    total_length: parse_expr_val(fields[3]),
                    radius_x_start: parse_expr_val(fields[4]),
                    radius_y_start: parse_expr_val(fields[5]),
                    radius_x_end: parse_expr_val(fields[6]),
                    radius_y_end: parse_expr_val(fields[7]),
                    wire_radius: parse_expr_val(fields[8]),
                });
            }
            "GM" => {
                let fields = split_fields(clean_rest);
                if fields.len() < 8 {
                    return Err(nec_err(line_no, "GM card requires at least 8 fields"));
                }
                let start_tag = if fields.len() >= 9 {
                    parse_u32(fields[8], line_no, "GM start_tag")?
                } else {
                    0
                };
                project.geometry.push(GeometryCommand::Transform {
                    tag_increment: parse_u32(fields[0], line_no, "GM tag_inc")?,
                    repeat_count: parse_usize(fields[1], line_no, "GM repeat")?,
                    rotate_deg: ExprVec3::new(
                        parse_expr_val(fields[2]),
                        parse_expr_val(fields[3]),
                        parse_expr_val(fields[4]),
                    ),
                    translate: ExprVec3::new(
                        parse_expr_val(fields[5]),
                        parse_expr_val(fields[6]),
                        parse_expr_val(fields[7]),
                    ),
                    start_tag,
                });
            }
            "GX" => {
                let fields = split_fields(clean_rest);
                if fields.len() < 2 {
                    return Err(nec_err(line_no, "GX card requires 2 fields"));
                }
                let tag_increment = parse_u32(fields[0], line_no, "GX tag_inc")?;
                let flags = parse_u32(fields[1], line_no, "GX flags")?;
                let reflect_x = (flags / 100) % 10 != 0;
                let reflect_y = (flags / 10) % 10 != 0;
                let reflect_z = flags % 10 != 0;
                project.geometry.push(GeometryCommand::Reflect {
                    tag_increment,
                    reflect_x,
                    reflect_y,
                    reflect_z,
                });
            }
            "GS" => {
                let fields = split_fields(clean_rest);
                let factor_str = fields
                    .get(2)
                    .or_else(|| fields.first())
                    .ok_or_else(|| nec_err(line_no, "GS card requires a scale factor"))?;
                project.geometry.push(GeometryCommand::Scale {
                    factor: parse_expr_val(factor_str),
                });
            }
            "GE" => {
                let fields = split_fields(clean_rest);
                if let Some(gpflag_str) = fields.first() {
                    let gpflag = parse_i32(gpflag_str, line_no, "GE gpflag")?;
                    if gpflag != 0 && matches!(project.ground, GroundModel::FreeSpace) {
                        project.ground = GroundModel::Perfect;
                    }
                }
            }
            "FR" => {
                let fields = split_fields(clean_rest);
                if fields.len() < 5 {
                    return Err(nec_err(line_no, "FR card requires at least 5 fields"));
                }
                let ifrq = parse_i32(fields[0], line_no, "FR type")?;
                let nfrq = parse_usize(fields[1], line_no, "FR count")?.max(1);
                let start_mhz = parse_f64(fields[4], line_no, "FR start_mhz")?;
                let step_mhz = if fields.len() >= 6 {
                    parse_f64(fields[5], line_no, "FR step_mhz")?
                } else {
                    0.0
                };
                project.frequency = FrequencySpec {
                    start_mhz,
                    step_mhz,
                    count: nfrq,
                    multiplicative: ifrq == 1,
                };
            }
            "EX" => {
                let fields = split_fields(clean_rest);
                if fields.len() < 5 {
                    return Err(nec_err(line_no, "EX card requires at least 5 fields"));
                }
                let ex_type = parse_i32(fields[0], line_no, "EX type")?;
                let i2 = parse_u32(fields[1], line_no, "EX tag")?;
                let i3 = parse_usize(fields[2], line_no, "EX seg")?;
                let f1 = parse_f64(fields[4], line_no, "EX f1")?;
                let f2 = fields
                    .get(5)
                    .map(|s| parse_f64(s, line_no, "EX f2"))
                    .transpose()?
                    .unwrap_or(0.0);
                let f3 = fields
                    .get(6)
                    .map(|s| parse_f64(s, line_no, "EX f3"))
                    .transpose()?
                    .unwrap_or(0.0);
                let f6 = fields
                    .get(9)
                    .map(|s| parse_f64(s, line_no, "EX f6"))
                    .transpose()?
                    .unwrap_or(0.0);
                match ex_type {
                    0 => project.excitations.push(Excitation::VoltageSource {
                        tag: i2,
                        segment: i3,
                        voltage: Complex64::new(f1, f2),
                    }),
                    5 => project.excitations.push(Excitation::CurrentSlopeSource {
                        tag: i2,
                        segment: i3,
                        voltage: Complex64::new(f1, f2),
                    }),
                    1..=3 => project.excitations.push(Excitation::PlaneWave {
                        theta_deg: f1,
                        phi_deg: f2,
                        eta_deg: f3,
                        axial_ratio: f6,
                    }),
                    4 => {
                        let f4 = fields
                            .get(7)
                            .map(|s| parse_f64(s, line_no, "EX f4"))
                            .transpose()?
                            .unwrap_or(0.0);
                        let f5 = fields
                            .get(8)
                            .map(|s| parse_f64(s, line_no, "EX f5"))
                            .transpose()?
                            .unwrap_or(0.0);
                        project.excitations.push(Excitation::ElementaryCurrent {
                            position: [f1, f2, f3],
                            theta_deg: f4,
                            phi_deg: f5,
                            moment: if f6 == 0.0 { 1.0 } else { f6 },
                        });
                    }
                    other => {
                        return Err(nec_err(line_no, &format!("unsupported EX type {other}")));
                    }
                }
            }
            "LD" => {
                let fields = split_fields(clean_rest);
                if fields.len() < 5 {
                    return Err(nec_err(line_no, "LD card requires at least 5 fields"));
                }
                let ld_type = parse_i32(fields[0], line_no, "LD type")?;
                if ld_type == -1 {
                    project.loads.clear();
                    continue;
                }
                let tag = parse_u32(fields[1], line_no, "LD tag")?;
                let seg_start = parse_usize(fields[2], line_no, "LD seg_start")?;
                let seg_end = parse_usize(fields[3], line_no, "LD seg_end")?;
                let f1 = parse_f64(fields[4], line_no, "LD f1")?;
                let f2 = fields
                    .get(5)
                    .map(|s| parse_f64(s, line_no, "LD f2"))
                    .transpose()?
                    .unwrap_or(0.0);
                let f3 = fields
                    .get(6)
                    .map(|s| parse_f64(s, line_no, "LD f3"))
                    .transpose()?
                    .unwrap_or(0.0);
                match ld_type {
                    0 | 2 => project.loads.push(Load::SeriesRlc {
                        tag,
                        seg_start,
                        seg_end,
                        r_ohm: f1,
                        l_henry: f2,
                        c_farad: f3,
                    }),
                    1 | 3 => project.loads.push(Load::ParallelRlc {
                        tag,
                        seg_start,
                        seg_end,
                        r_ohm: f1,
                        l_henry: f2,
                        c_farad: f3,
                    }),
                    4 => project.loads.push(Load::FixedImpedance {
                        tag,
                        seg_start,
                        seg_end,
                        z_ohm: Complex64::new(f1, f2),
                    }),
                    5 => project.loads.push(Load::Conductivity {
                        tag,
                        seg_start,
                        seg_end,
                        sigma_s_per_m: f1,
                    }),
                    other => {
                        return Err(nec_err(line_no, &format!("unsupported LD type {other}")));
                    }
                }
            }
            "TL" => {
                let fields = split_fields(clean_rest);
                if fields.len() < 6 {
                    return Err(nec_err(line_no, "TL card requires at least 6 fields"));
                }
                let z0_raw = parse_f64(fields[4], line_no, "TL z0")?;
                let y1r = opt_f64(&fields, 6, line_no)?;
                let y1i = opt_f64(&fields, 7, line_no)?;
                let y2r = opt_f64(&fields, 8, line_no)?;
                let y2i = opt_f64(&fields, 9, line_no)?;
                project.transmission_lines.push(TransmissionLine {
                    tag1: parse_u32(fields[0], line_no, "TL tag1")?,
                    seg1: parse_usize(fields[1], line_no, "TL seg1")?,
                    tag2: parse_u32(fields[2], line_no, "TL tag2")?,
                    seg2: parse_usize(fields[3], line_no, "TL seg2")?,
                    z0_ohm: z0_raw.abs(),
                    length_m: parse_f64(fields[5], line_no, "TL length")?,
                    y1_shunt: Complex64::new(y1r, y1i),
                    y2_shunt: Complex64::new(y2r, y2i),
                    crossed: z0_raw < 0.0,
                });
            }
            "NT" => {
                let fields = split_fields(clean_rest);
                if fields.len() < 10 {
                    return Err(nec_err(line_no, "NT card requires 10 fields"));
                }
                project.networks.push(TwoPortNetwork {
                    tag1: parse_u32(fields[0], line_no, "NT tag1")?,
                    seg1: parse_usize(fields[1], line_no, "NT seg1")?,
                    tag2: parse_u32(fields[2], line_no, "NT tag2")?,
                    seg2: parse_usize(fields[3], line_no, "NT seg2")?,
                    y11: Complex64::new(
                        parse_f64(fields[4], line_no, "NT y11r")?,
                        parse_f64(fields[5], line_no, "NT y11i")?,
                    ),
                    y12: Complex64::new(
                        parse_f64(fields[6], line_no, "NT y12r")?,
                        parse_f64(fields[7], line_no, "NT y12i")?,
                    ),
                    y22: Complex64::new(
                        parse_f64(fields[8], line_no, "NT y22r")?,
                        parse_f64(fields[9], line_no, "NT y22i")?,
                    ),
                });
            }
            "GN" => {
                let fields = split_fields(clean_rest);
                if fields.is_empty() {
                    return Err(nec_err(line_no, "GN card requires ground type"));
                }
                let gn_type = parse_i32(fields[0], line_no, "GN type")?;
                let nradl = fields
                    .get(1)
                    .map(|s| parse_usize(s, line_no, "GN nradl"))
                    .transpose()?
                    .unwrap_or(0);
                let eps_r = opt_f64(&fields, 4, line_no)?;
                let sigma = opt_f64(&fields, 5, line_no)?;
                project.ground = match gn_type {
                    -1 => GroundModel::FreeSpace,
                    1 => GroundModel::Perfect,
                    0 if nradl > 0 => GroundModel::RadialScreen {
                        eps_r,
                        sigma_s_per_m: sigma,
                        num_radials: nradl,
                        radial_length_m: opt_f64(&fields, 6, line_no)?,
                        radial_radius_m: opt_f64(&fields, 7, line_no)?,
                    },
                    0 => GroundModel::ReflectionCoefficient {
                        eps_r,
                        sigma_s_per_m: sigma,
                    },
                    2 => GroundModel::SommerfeldNorton {
                        eps_r,
                        sigma_s_per_m: sigma,
                    },
                    other => {
                        return Err(nec_err(line_no, &format!("unsupported GN type {other}")));
                    }
                };
            }
            "GD" => {
                let fields = split_fields(clean_rest);
                if fields.len() < 8 {
                    return Err(nec_err(line_no, "GD card requires 8 fields"));
                }
                let (eps1, sig1) = match project.ground {
                    GroundModel::ReflectionCoefficient {
                        eps_r,
                        sigma_s_per_m,
                    }
                    | GroundModel::SommerfeldNorton {
                        eps_r,
                        sigma_s_per_m,
                    } => (eps_r, sigma_s_per_m),
                    _ => (13.0, 0.005),
                };
                project.ground = GroundModel::TwoMediumCliff {
                    eps_r_1: eps1,
                    sigma_1: sig1,
                    eps_r_2: parse_f64(fields[4], line_no, "GD eps2")?,
                    sigma_2: parse_f64(fields[5], line_no, "GD sig2")?,
                    cliff_distance_m: parse_f64(fields[6], line_no, "GD clt")?,
                    cliff_height_m: parse_f64(fields[7], line_no, "GD cht")?,
                };
            }
            "EK" => {
                let fields = split_fields(clean_rest);
                let flag = fields
                    .first()
                    .map(|s| parse_i32(s, line_no, "EK flag"))
                    .transpose()?
                    .unwrap_or(0);
                project.extended_kernel = flag != -1;
            }
            "IS" => {
                let fields = split_fields(clean_rest);
                if fields.len() < 6 {
                    return Err(nec_err(line_no, "IS card requires 6 fields"));
                }
                project.sheaths.push(InsulatedSheath {
                    tag: parse_u32(fields[0], line_no, "IS tag")?,
                    seg_start: parse_usize(fields[1], line_no, "IS seg_start")?,
                    seg_end: parse_usize(fields[2], line_no, "IS seg_end")?,
                    eps_r: parse_f64(fields[3], line_no, "IS eps_r")?,
                    sigma_s_per_m: parse_f64(fields[4], line_no, "IS sigma")?,
                    outer_radius_m: parse_f64(fields[5], line_no, "IS outer_radius")?,
                    tan_delta: 0.0,
                    material_name: None,
                });
            }
            "SP" => {
                let fields = split_fields(clean_rest);
                if fields.len() < 8 {
                    return Err(nec_err(line_no, "SP card requires 8 fields"));
                }
                let x = parse_f64(fields[2], line_no, "SP x")?;
                let y = parse_f64(fields[3], line_no, "SP y")?;
                let z = parse_f64(fields[4], line_no, "SP z")?;
                let elev = parse_f64(fields[5], line_no, "SP elev")?.to_radians();
                let azim = parse_f64(fields[6], line_no, "SP azim")?.to_radians();
                let area = parse_f64(fields[7], line_no, "SP area")?.max(1e-9);
                let normal =
                    Vec3::new(elev.cos() * azim.cos(), elev.cos() * azim.sin(), elev.sin());
                project.patches.push(SurfacePatch {
                    center: Vec3::new(x, y, z),
                    normal,
                    area_m2: area,
                });
            }
            "RP" | "XQ" | "EN" | "PT" | "PQ" | "NE" | "NH" | "KH" => {}
            _ => {}
        }
    }

    Ok(project)
}

/// Exports a [`Project`] to a standard NEC-2 / 4NEC2 card deck string.
pub fn export_nec(project: &Project) -> String {
    let mut out = String::new();

    if project.comments.is_empty() {
        out.push_str(&format!("CM {}\n", project.name));
    } else {
        for c in &project.comments {
            out.push_str(&format!("CM {c}\n"));
        }
    }
    out.push_str("CE\n");

    for (name, val) in &project.parameters {
        out.push_str(&format!("SY {name}={}\n", val.to_sy_expr()));
    }

    for cmd in &project.geometry {
        match cmd {
            GeometryCommand::Wire {
                tag,
                segments,
                start,
                end,
                radius,
                length_ratio,
                radius_ratio,
            } => {
                let has_taper = length_ratio.is_some() || radius_ratio.is_some();
                let r_str = if has_taper {
                    "0".to_string()
                } else {
                    format_expr(radius)
                };
                out.push_str(&format!(
                    "GW {tag} {segments} {} {} {} {} {} {} {r_str}\n",
                    format_expr(&start.x),
                    format_expr(&start.y),
                    format_expr(&start.z),
                    format_expr(&end.x),
                    format_expr(&end.y),
                    format_expr(&end.z),
                ));
                if has_taper {
                    let rdel = length_ratio
                        .as_ref()
                        .map(format_expr)
                        .unwrap_or_else(|| "1".to_string());
                    let r1 = format_expr(radius);
                    let r2 = match (radius, radius_ratio) {
                        (ExprValue::Number(a), Some(ExprValue::Number(rr))) if *segments > 1 => {
                            format_num(a * rr.powi((*segments - 1) as i32))
                        }
                        _ => r1.clone(),
                    };
                    out.push_str(&format!("GC 0 0 {rdel} {r1} {r2}\n"));
                }
            }
            GeometryCommand::Arc {
                tag,
                segments,
                arc_radius,
                start_angle_deg,
                end_angle_deg,
                wire_radius,
            } => {
                out.push_str(&format!(
                    "GA {tag} {segments} {} {} {} {}\n",
                    format_expr(arc_radius),
                    format_expr(start_angle_deg),
                    format_expr(end_angle_deg),
                    format_expr(wire_radius),
                ));
            }
            GeometryCommand::Helix {
                tag,
                segments,
                spacing,
                total_length,
                radius_x_start,
                radius_y_start,
                radius_x_end,
                radius_y_end,
                wire_radius,
            } => {
                out.push_str(&format!(
                    "GH {tag} {segments} {} {} {} {} {} {} {}\n",
                    format_expr(spacing),
                    format_expr(total_length),
                    format_expr(radius_x_start),
                    format_expr(radius_y_start),
                    format_expr(radius_x_end),
                    format_expr(radius_y_end),
                    format_expr(wire_radius),
                ));
            }
            GeometryCommand::Transform {
                tag_increment,
                repeat_count,
                rotate_deg,
                translate,
                start_tag,
            } => {
                out.push_str(&format!(
                    "GM {tag_increment} {repeat_count} {} {} {} {} {} {} {start_tag}\n",
                    format_expr(&rotate_deg.x),
                    format_expr(&rotate_deg.y),
                    format_expr(&rotate_deg.z),
                    format_expr(&translate.x),
                    format_expr(&translate.y),
                    format_expr(&translate.z),
                ));
            }
            GeometryCommand::Reflect {
                tag_increment,
                reflect_x,
                reflect_y,
                reflect_z,
            } => {
                let flags = u32::from(*reflect_x) * 100
                    + u32::from(*reflect_y) * 10
                    + u32::from(*reflect_z);
                out.push_str(&format!("GX {tag_increment} {flags:03}\n"));
            }
            GeometryCommand::Scale { factor } => {
                out.push_str(&format!("GS 0 0 {}\n", format_expr(factor)));
            }
        }
    }

    let gpflag = i32::from(!matches!(project.ground, GroundModel::FreeSpace));
    out.push_str(&format!("GE {gpflag}\n"));

    if project.extended_kernel {
        out.push_str("EK 0\n");
    }

    match &project.ground {
        GroundModel::FreeSpace => {}
        GroundModel::Perfect => out.push_str("GN 1\n"),
        GroundModel::ReflectionCoefficient {
            eps_r,
            sigma_s_per_m,
        } => out.push_str(&format!(
            "GN 0 0 0 0 {} {}\n",
            format_num(*eps_r),
            format_num(*sigma_s_per_m)
        )),
        GroundModel::SommerfeldNorton {
            eps_r,
            sigma_s_per_m,
        } => out.push_str(&format!(
            "GN 2 0 0 0 {} {}\n",
            format_num(*eps_r),
            format_num(*sigma_s_per_m)
        )),
        GroundModel::RadialScreen {
            eps_r,
            sigma_s_per_m,
            num_radials,
            radial_length_m,
            radial_radius_m,
        } => out.push_str(&format!(
            "GN 0 {num_radials} 0 0 {} {} {} {}\n",
            format_num(*eps_r),
            format_num(*sigma_s_per_m),
            format_num(*radial_length_m),
            format_num(*radial_radius_m)
        )),
        GroundModel::TwoMediumCliff {
            eps_r_1,
            sigma_1,
            eps_r_2,
            sigma_2,
            cliff_distance_m,
            cliff_height_m,
        } => {
            out.push_str(&format!(
                "GN 0 0 0 0 {} {}\n",
                format_num(*eps_r_1),
                format_num(*sigma_1)
            ));
            out.push_str(&format!(
                "GD 0 0 0 0 {} {} {} {}\n",
                format_num(*eps_r_2),
                format_num(*sigma_2),
                format_num(*cliff_distance_m),
                format_num(*cliff_height_m)
            ));
        }
    }

    for load in &project.loads {
        match load {
            Load::SeriesRlc {
                tag,
                seg_start,
                seg_end,
                r_ohm,
                l_henry,
                c_farad,
            } => out.push_str(&format!(
                "LD 0 {tag} {seg_start} {seg_end} {} {} {}\n",
                format_num(*r_ohm),
                format_num(*l_henry),
                format_num(*c_farad)
            )),
            Load::ParallelRlc {
                tag,
                seg_start,
                seg_end,
                r_ohm,
                l_henry,
                c_farad,
            } => out.push_str(&format!(
                "LD 1 {tag} {seg_start} {seg_end} {} {} {}\n",
                format_num(*r_ohm),
                format_num(*l_henry),
                format_num(*c_farad)
            )),
            Load::FixedImpedance {
                tag,
                seg_start,
                seg_end,
                z_ohm,
            } => out.push_str(&format!(
                "LD 4 {tag} {seg_start} {seg_end} {} {}\n",
                format_num(z_ohm.re),
                format_num(z_ohm.im)
            )),
            Load::Conductivity {
                tag,
                seg_start,
                seg_end,
                sigma_s_per_m,
            } => out.push_str(&format!(
                "LD 5 {tag} {seg_start} {seg_end} {}\n",
                format_num(*sigma_s_per_m)
            )),
        }
    }

    for sh in &project.sheaths {
        out.push_str(&format!(
            "IS {} {} {} {} {} {}\n",
            sh.tag,
            sh.seg_start,
            sh.seg_end,
            format_num(sh.eps_r),
            format_num(sh.sigma_s_per_m),
            format_num(sh.outer_radius_m),
        ));
    }

    for tl in &project.transmission_lines {
        let z0 = if tl.crossed { -tl.z0_ohm } else { tl.z0_ohm };
        out.push_str(&format!(
            "TL {} {} {} {} {} {} {} {} {} {}\n",
            tl.tag1,
            tl.seg1,
            tl.tag2,
            tl.seg2,
            format_num(z0),
            format_num(tl.length_m),
            format_num(tl.y1_shunt.re),
            format_num(tl.y1_shunt.im),
            format_num(tl.y2_shunt.re),
            format_num(tl.y2_shunt.im),
        ));
    }

    for nt in &project.networks {
        out.push_str(&format!(
            "NT {} {} {} {} {} {} {} {} {} {}\n",
            nt.tag1,
            nt.seg1,
            nt.tag2,
            nt.seg2,
            format_num(nt.y11.re),
            format_num(nt.y11.im),
            format_num(nt.y12.re),
            format_num(nt.y12.im),
            format_num(nt.y22.re),
            format_num(nt.y22.im),
        ));
    }

    let ifrq = i32::from(project.frequency.multiplicative);
    out.push_str(&format!(
        "FR {ifrq} {} 0 0 {} {}\n",
        project.frequency.count.max(1),
        format_num(project.frequency.start_mhz),
        format_num(project.frequency.step_mhz),
    ));

    for ex in &project.excitations {
        match ex {
            Excitation::VoltageSource {
                tag,
                segment,
                voltage,
            } => out.push_str(&format!(
                "EX 0 {tag} {segment} 0 {} {}\n",
                format_num(voltage.re),
                format_num(voltage.im)
            )),
            Excitation::CurrentSlopeSource {
                tag,
                segment,
                voltage,
            } => out.push_str(&format!(
                "EX 5 {tag} {segment} 0 {} {}\n",
                format_num(voltage.re),
                format_num(voltage.im)
            )),
            Excitation::PlaneWave {
                theta_deg,
                phi_deg,
                eta_deg,
                axial_ratio,
            } => out.push_str(&format!(
                "EX 1 1 1 0 {} {} {} 0 0 {}\n",
                format_num(*theta_deg),
                format_num(*phi_deg),
                format_num(*eta_deg),
                format_num(*axial_ratio)
            )),
            Excitation::ElementaryCurrent {
                position,
                theta_deg,
                phi_deg,
                moment,
            } => out.push_str(&format!(
                "EX 4 0 0 0 {} {} {} {} {} {}\n",
                format_num(position[0]),
                format_num(position[1]),
                format_num(position[2]),
                format_num(*theta_deg),
                format_num(*phi_deg),
                format_num(*moment)
            )),
        }
    }

    out.push_str("XQ\nEN\n");
    out
}

fn split_card_mnemonic(line: &str) -> (&str, &str) {
    if line.len() >= 2 {
        let bytes = line.as_bytes();
        if bytes[0].is_ascii_alphabetic() && bytes[1].is_ascii_alphabetic() {
            let rest = &line[2..];
            if rest.is_empty()
                || rest.starts_with(char::is_whitespace)
                || rest.starts_with(',')
                || rest.starts_with('\t')
            {
                return (&line[..2], rest);
            }
        }
    }
    match line.find(char::is_whitespace) {
        Some(pos) => (&line[..pos], &line[pos..]),
        None => (line, ""),
    }
}

fn is_known_card(card: &str) -> bool {
    matches!(
        card,
        "SY" | "GW"
            | "GC"
            | "GA"
            | "GH"
            | "GM"
            | "GX"
            | "GS"
            | "GE"
            | "FR"
            | "EX"
            | "LD"
            | "IS"
            | "TL"
            | "NT"
            | "GN"
            | "GD"
            | "EK"
            | "RP"
            | "XQ"
            | "EN"
            | "SP"
            | "SM"
            | "SC"
    )
}

fn strip_inline_comment(s: &str) -> &str {
    let end = s.find(['!', '\'']).unwrap_or(s.len());
    &s[..end]
}

fn parse_sy_card(rest: &str, line_no: usize, project: &mut Project) -> Result<(), CoreError> {
    for part in rest.split(',') {
        let p = part.trim();
        if p.is_empty() {
            continue;
        }
        let Some((lhs, rhs)) = p.split_once('=') else {
            return Err(nec_err(line_no, "SY card requires 'name=expr'"));
        };
        let name = lhs.trim();
        let expr = rhs.trim();
        if name.is_empty() || expr.is_empty() {
            return Err(nec_err(line_no, "SY card has empty name or expression"));
        }
        project
            .parameters
            .insert(name.to_string(), Variable::from(parse_expr_val(expr)));
    }
    Ok(())
}

fn split_fields(s: &str) -> Vec<&str> {
    s.split(|c: char| c.is_whitespace() || c == ',')
        .filter(|tok| !tok.is_empty())
        .collect()
}

fn parse_expr_val(s: &str) -> ExprValue {
    let trimmed = s.trim();
    if let Ok(n) = trimmed.parse::<f64>() {
        ExprValue::Number(n)
    } else {
        ExprValue::Expr(trimmed.to_string())
    }
}

fn format_expr(v: &ExprValue) -> String {
    match v {
        ExprValue::Number(n) => format_num(*n),
        ExprValue::Expr(s) => s.clone(),
    }
}

fn format_num(v: f64) -> String {
    if v == 0.0 {
        "0".to_string()
    } else {
        format!("{v}")
    }
}

fn nec_err(line: usize, msg: &str) -> CoreError {
    CoreError::NecParse {
        line,
        message: msg.to_string(),
    }
}

fn parse_u32(s: &str, line: usize, label: &str) -> Result<u32, CoreError> {
    s.parse::<u32>()
        .map_err(|_| nec_err(line, &format!("invalid {label}: '{s}'")))
}

fn parse_i32(s: &str, line: usize, label: &str) -> Result<i32, CoreError> {
    s.parse::<i32>()
        .map_err(|_| nec_err(line, &format!("invalid {label}: '{s}'")))
}

fn parse_usize(s: &str, line: usize, label: &str) -> Result<usize, CoreError> {
    s.parse::<usize>()
        .map_err(|_| nec_err(line, &format!("invalid {label}: '{s}'")))
}

fn parse_f64(s: &str, line: usize, label: &str) -> Result<f64, CoreError> {
    s.parse::<f64>()
        .map_err(|_| nec_err(line, &format!("invalid {label}: '{s}'")))
}

fn opt_f64(fields: &[&str], idx: usize, line: usize) -> Result<f64, CoreError> {
    match fields.get(idx) {
        Some(s) => parse_f64(s, line, "float field"),
        None => Ok(0.0),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrips_symbolic_4nec2_deck() {
        let deck = r#"
CM 2m Half-Wave Dipole
CM Author: Jakob
CE
SY len=0.95
SY half=len/2
GW 1 11 0 0 -half 0 0 half 0.001
GE 0
EK 0
LD 5 1 1 11 5.8e7
FR 0 3 0 0 144 2
EX 0 1 6 0 1 0
XQ
EN
"#;
        let proj = parse_nec(deck).unwrap();
        assert_eq!(proj.name, "2m Half-Wave Dipole");
        assert_eq!(proj.comments.len(), 2);
        assert!(proj.extended_kernel);
        assert_eq!(proj.parameters.len(), 2);
        assert_eq!(proj.geometry.len(), 1);
        assert_eq!(proj.loads.len(), 1);
        assert_eq!(proj.excitations.len(), 1);

        let exported = export_nec(&proj);
        let reparsed = parse_nec(&exported).unwrap();
        assert_eq!(reparsed, proj);

        let soa = reparsed.compile_segments(146.0).unwrap();
        assert_eq!(soa.len(), 11);
        assert!((soa.z1[0] - (-0.475)).abs() < 1e-12);
        assert!((soa.z2[10] - 0.475).abs() < 1e-12);
    }

    #[test]
    fn parses_ground_tl_nt_and_transforms() {
        let deck = r#"
CM Phased Array
CE
GW 1 5 0 0 1 0 0 2 0.002
GM 10 1 0 0 0 0.5 0 0 1
GX 100 010
GE 1
GN 2 0 0 0 13 0.005
TL 1 3 11 3 50 0.5 0 0 0 0
NT 1 1 11 1 0.02 0 -0.01 0 0.02 0
FR 0 1 0 0 146 0
EX 0 1 3 0 1 0
EN
"#;
        let proj = parse_nec(deck).unwrap();
        assert_eq!(proj.geometry.len(), 3);
        assert_eq!(proj.transmission_lines.len(), 1);
        assert_eq!(proj.networks.len(), 1);
        assert!(matches!(
            proj.ground,
            GroundModel::SommerfeldNorton { eps_r, .. } if (eps_r - 13.0).abs() < 1e-9
        ));

        let exported = export_nec(&proj);
        let reparsed = parse_nec(&exported).unwrap();
        assert_eq!(reparsed, proj);
    }
}
