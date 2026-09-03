//! Motor de geração de PDF vetorial, 100% Rust, sem dependências externas.
//! Gera um PDF válido (PDF-1.4) com fontes Helvetica embutidas por referência,
//! codificação WinAnsi (suporta acentos do português) e tabela xref correta.

use crate::ats::ResumeData;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PdfOptions {
    pub page_size: String, // "a4" | "letter"
    pub margin: f32,       // em pontos (1/72 pol)
    pub font_size: f32,
    pub line_height: f32,
}

impl Default for PdfOptions {
    fn default() -> Self {
        Self {
            page_size: "a4".to_string(),
            margin: 56.7, // ~20 mm
            font_size: 10.5,
            line_height: 1.45,
        }
    }
}

const NAVY: (f32, f32, f32) = (0.10, 0.20, 0.42);
const GRAY: (f32, f32, f32) = (0.38, 0.38, 0.38);
const BLACK: (f32, f32, f32) = (0.0, 0.0, 0.0);

pub fn generate_pdf(data: &ResumeData, options: &PdfOptions) -> Vec<u8> {
    let mut b = PdfBuilder::new(options);
    let info = &data.personal_info;

    // ---------- Cabeçalho ----------
    b.ensure(60.0);
    b.text(&info.full_name, 22.0, true, NAVY);
    b.y -= 26.0;

    let contact: Vec<&str> = [info.email.trim(), info.phone.trim(), info.location.trim()]
        .into_iter()
        .filter(|s| !s.is_empty())
        .collect();
    if !contact.is_empty() {
        b.text(&contact.join("  |  "), 9.5, false, GRAY);
        b.y -= 13.0;
    }

    let links: Vec<&str> = [info.linkedin.trim(), info.website.trim()]
        .into_iter()
        .filter(|s| !s.is_empty())
        .collect();
    if !links.is_empty() {
        b.text(&links.join("  |  "), 9.5, false, GRAY);
        b.y -= 13.0;
    }

    b.rule();
    b.y -= 18.0;

    // ---------- Resumo ----------
    if !data.summary.trim().is_empty() {
        b.heading("RESUMO PROFISSIONAL");
        b.paragraph(&data.summary, options.font_size, false, BLACK);
        b.y -= 12.0;
    }

    // ---------- Experiência ----------
    if !data.experience.is_empty() {
        b.heading("EXPERIÊNCIA PROFISSIONAL");
        for exp in &data.experience {
            b.ensure(50.0);

            let title = if exp.company.trim().is_empty() {
                exp.position.clone()
            } else {
                format!("{} — {}", exp.position, exp.company)
            };
            b.text(&title, 11.5, true, BLACK);
            b.y -= 15.0;

            let period = if exp.current {
                format!("{} – Presente", exp.start_date)
            } else if exp.end_date.trim().is_empty() {
                exp.start_date.clone()
            } else {
                format!("{} – {}", exp.start_date, exp.end_date)
            };
            if !period.trim().is_empty() {
                b.text(&period, 9.5, false, GRAY);
                b.y -= 13.0;
            }

            b.paragraph(&exp.description, options.font_size, false, BLACK);
            b.y -= 10.0;
        }
        b.y -= 4.0;
    }

    // ---------- Formação ----------
    if !data.education.is_empty() {
        b.heading("FORMAÇÃO ACADÊMICA");
        for edu in &data.education {
            b.ensure(40.0);

            let degree = if edu.field.trim().is_empty() {
                edu.degree.clone()
            } else {
                format!("{} em {}", edu.degree, edu.field)
            };
            let title = if edu.institution.trim().is_empty() {
                degree
            } else {
                format!("{} — {}", degree, edu.institution)
            };
            b.text(&title, 11.5, true, BLACK);
            b.y -= 15.0;

            let period = format!("{} – {}", edu.start_date, edu.end_date);
            if period.trim_matches(|c| c == ' ' || c == '–').trim().len() > 0 {
                b.text(&period, 9.5, false, GRAY);
                b.y -= 13.0;
            }

            if !edu.gpa.trim().is_empty() {
                b.text(&format!("Média: {}", edu.gpa), 9.5, false, GRAY);
                b.y -= 13.0;
            }

            b.y -= 6.0;
        }
        b.y -= 4.0;
    }

    // ---------- Habilidades ----------
    if !data.skills.is_empty() {
        b.heading("HABILIDADES");
        b.paragraph(&data.skills.join("  •  "), options.font_size, false, BLACK);
        b.y -= 12.0;
    }

    // ---------- Projetos ----------
    if !data.projects.is_empty() {
        b.heading("PROJETOS");
        for proj in &data.projects {
            b.ensure(40.0);
            b.text(&proj.name, 11.5, true, BLACK);
            b.y -= 15.0;

            b.paragraph(&proj.description, options.font_size, false, BLACK);

            if !proj.technologies.is_empty() {
                b.paragraph(
                    &format!("Tecnologias: {}", proj.technologies.join(", ")),
                    9.5,
                    false,
                    GRAY,
                );
            }
            if !proj.url.trim().is_empty() {
                b.paragraph(&proj.url, 9.5, false, GRAY);
            }
            b.y -= 10.0;
        }
    }

    b.build()
}

struct PdfBuilder {
    opts: PdfOptions,
    pages: Vec<Vec<u8>>,
    cur: Vec<u8>,
    y: f32,
    w: f32,
    h: f32,
}

impl PdfBuilder {
    fn new(opts: &PdfOptions) -> Self {
        let (w, h) = match opts.page_size.as_str() {
            "letter" => (612.0, 792.0),
            _ => (595.28, 841.89), // A4
        };
        Self {
            opts: opts.clone(),
            pages: Vec::new(),
            cur: Vec::new(),
            y: h - opts.margin,
            w,
            h,
        }
    }

    fn new_page(&mut self) {
        self.pages.push(std::mem::take(&mut self.cur));
        self.y = self.h - self.opts.margin;
    }

    fn ensure(&mut self, needed: f32) {
        if self.y - needed < self.opts.margin {
            self.new_page();
        }
    }

    fn text(&mut self, text: &str, size: f32, bold: bool, color: (f32, f32, f32)) {
        let font = if bold { "F1" } else { "F2" };
        let prefix = format!(
            "BT /{} {:.2} Tf {:.3} {:.3} {:.3} rg 1 0 0 1 {:.2} {:.2} Tm (",
            font, size, color.0, color.1, color.2, self.opts.margin, self.y
        );
        self.cur.extend_from_slice(prefix.as_bytes());
        self.cur.extend_from_slice(&escape_pdf(text));
        self.cur.extend_from_slice(b") Tj ET\n");
    }

    fn rule(&mut self) {
        let line = format!(
            "{:.3} {:.3} {:.3} RG 0.8 w {:.2} {:.2} m {:.2} {:.2} l S\n",
            NAVY.0,
            NAVY.1,
            NAVY.2,
            self.opts.margin,
            self.y,
            self.w - self.opts.margin,
            self.y
        );
        self.cur.extend_from_slice(line.as_bytes());
    }

    fn heading(&mut self, title: &str) {
        self.ensure(34.0);
        self.y -= 4.0;
        self.text(title, 12.5, true, NAVY);
        self.y -= 5.0;
        self.rule();
        self.y -= 14.0;
    }

    fn paragraph(&mut self, text: &str, size: f32, bold: bool, color: (f32, f32, f32)) {
        for line in self.wrap(text, size) {
            self.ensure(size * 2.0);
            self.text(&line, size, bold, color);
            self.y -= size * self.opts.line_height;
        }
    }

    fn wrap(&self, text: &str, size: f32) -> Vec<String> {
        let max_chars = ((self.w - 2.0 * self.opts.margin) / (size * 0.5)).max(10.0) as usize;
        let mut lines = Vec::new();

        for raw in text.split('\n') {
            let mut cur = String::new();
            for word in raw.split_whitespace() {
                let cur_len = cur.chars().count();
                let word_len = word.chars().count();
                let needed = if cur.is_empty() { word_len } else { cur_len + 1 + word_len };

                if needed <= max_chars {
                    if !cur.is_empty() {
                        cur.push(' ');
                    }
                    cur.push_str(word);
                } else {
                    if !cur.is_empty() {
                        lines.push(std::mem::take(&mut cur));
                    }
                    if word_len > max_chars {
                        lines.push(word.to_string());
                    } else {
                        cur = word.to_string();
                    }
                }
            }
            if !cur.is_empty() {
                lines.push(cur);
            }
        }

        lines
    }

    fn build(mut self) -> Vec<u8> {
        if !self.cur.is_empty() || self.pages.is_empty() {
            self.pages.push(std::mem::take(&mut self.cur));
        }

        let n = self.pages.len();
        let f1 = 3 + 2 * n;
        let f2 = f1 + 1;
        let total = f2;

        let mut out: Vec<u8> = Vec::new();
        out.extend_from_slice(b"%PDF-1.4\n%\xE2\xE3\xCF\xD3\n");

        let mut offsets = vec![0usize; total + 1];

        write_obj(&mut out, &mut offsets, 1, b"<< /Type /Catalog /Pages 2 0 R >>".to_vec());

        let kids: String = (0..n)
            .map(|i| format!("{} 0 R ", 3 + i))
            .collect::<String>()
            .trim_end()
            .to_string();
        write_obj(
            &mut out,
            &mut offsets,
            2,
            format!("<< /Type /Pages /Kids [{}] /Count {} >>", kids, n).into_bytes(),
        );

        for (i, content) in self.pages.iter().enumerate() {
            let page_num = 3 + i;
            let content_num = 3 + n + i;

            let page = format!(
                "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {:.2} {:.2}] \
                 /Resources << /Font << /F1 {} 0 R /F2 {} 0 R >> >> \
                 /Contents {} 0 R >>",
                self.w, self.h, f1, f2, content_num
            );
            write_obj(&mut out, &mut offsets, page_num, page.into_bytes());

            let mut cbody = format!("<< /Length {} >>\nstream\n", content.len()).into_bytes();
            cbody.extend_from_slice(content);
            cbody.extend_from_slice(b"endstream");
            write_obj(&mut out, &mut offsets, content_num, cbody);
        }

        write_obj(
            &mut out,
            &mut offsets,
            f1,
            b"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica-Bold /Encoding /WinAnsiEncoding >>"
                .to_vec(),
        );
        write_obj(
            &mut out,
            &mut offsets,
            f2,
            b"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica /Encoding /WinAnsiEncoding >>"
                .to_vec(),
        );

        let xref_pos = out.len();
        out.extend_from_slice(format!("xref\n0 {}\n", total + 1).as_bytes());
        out.extend_from_slice(b"0000000000 65535 f \n");
        for num in 1..=total {
            out.extend_from_slice(format!("{:010} 00000 n \n", offsets[num]).as_bytes());
        }
        out.extend_from_slice(
            format!(
                "trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{}\n%%EOF",
                total + 1,
                xref_pos
            )
            .as_bytes(),
        );

        out
    }
}

fn write_obj(out: &mut Vec<u8>, offsets: &mut Vec<usize>, num: usize, body: Vec<u8>) {
    offsets[num] = out.len();
    out.extend_from_slice(format!("{} 0 obj\n", num).as_bytes());
    out.extend_from_slice(&body);
    out.extend_from_slice(b"\nendobj\n");
}

/// Converte UTF-8 para WinAnsi (Latin-1 + extensões) e escapa caracteres
/// especiais do formato PDF. Acentos do português (á, ç, ã, é...) são <= 0xFF.
fn escape_pdf(s: &str) -> Vec<u8> {
    let mut out = Vec::with_capacity(s.len());
    for c in s.chars() {
        let b = match c {
            '•' => 0x95,
            '–' => 0x96,
            '—' => 0x97,
            '\u{2018}' => 0x91,
            '\u{2019}' => 0x92,
            '\u{201C}' => 0x93,
            '\u{201D}' => 0x94,
            '…' => 0x85,
            c if (c as u32) <= 0xFF => c as u8,
            _ => b'?',
        };
        match b {
            b'(' | b')' | b'\\' => {
                out.push(b'\\');
                out.push(b);
            }
            _ => out.push(b),
        }
    }
    out
}