//! Tool MiyuExport — tool.export.pdf.render.
//! Rend un PDF à partir d'un template et de données fournis ; ne décide pas du contenu.

use crate::context::GovernedContext;
use crate::errors::MiyuExportError;
use printpdf::{
    Codepoint, Mm, Op, ParsedFont, PdfDocument, PdfFontHandle, PdfPage, PdfSaveOptions, Point, Pt,
    TextItem,
};
use read_fonts::tables::kern::Subtable;
use read_fonts::types::GlyphId;
use read_fonts::{FontRef, TableProvider};
use std::collections::HashMap;
use std::path::Path;

/// Répertoire par défaut pour les polices (LiberationSans : *-Regular.ttf, etc.).
const DEFAULT_FONT_DIR: &str = "./fonts";
/// Police du document.
const FONT_FILE: &str = "LiberationSans-Regular.ttf";
/// Corps du texte, en points.
const FONT_SIZE: f32 = 12.0;
/// Page A4, sans marge.
const PAGE_WIDTH: Mm = Mm(210.0);
const PAGE_HEIGHT: Mm = Mm(297.0);

/// @id miyuexport_tool_pdf_render
/// @role mutator
/// @layer tool
/// @do pdf_render_under_governance
//@human / @human Rend un PDF à partir d'un template et de données fournis.
/// tool.export.pdf.render — ne décide pas du contenu.
pub fn render(
    ctx: &GovernedContext,
    template: &str,
    data: &HashMap<String, String>,
) -> Result<Vec<u8>, MiyuExportError> {
    if !ctx.has_mandate() {
        return Err(MiyuExportError::NoMandate);
    }
    let path = Path::new(DEFAULT_FONT_DIR).join(FONT_FILE);
    let font_bytes = std::fs::read(&path)
        .map_err(|e| MiyuExportError::Io(format!("{} : {e}", path.display())))?;
    render_with_font(&font_bytes, &substitute_template(template, data))
}

/// Compose le texte en un seul paragraphe, en pages A4, avec la police fournie.
fn render_with_font(font_bytes: &[u8], content: &str) -> Result<Vec<u8>, MiyuExportError> {
    let metrics = FontMetrics::new(font_bytes)?;
    let mut document = PdfDocument::new("Export");
    let font = PdfFontHandle::External(document.add_font(&metrics.font));

    let page_width = PAGE_WIDTH.into_pt().0;
    let page_height = PAGE_HEIGHT.into_pt().0;
    let new_page = |ops| PdfPage::new(PAGE_WIDTH, PAGE_HEIGHT, ops);

    let mut pages = Vec::new();
    let mut ops = Vec::new();
    let mut top = 0.0_f32;
    for line in wrap(&metrics, content, page_width) {
        if top + metrics.glyph_height > page_height {
            pages.push(new_page(std::mem::take(&mut ops)));
            top = 0.0;
        }
        ops.extend([
            Op::StartTextSection,
            Op::SetTextCursor {
                pos: Point {
                    x: Pt(0.0),
                    y: Pt(page_height - top - metrics.glyph_height),
                },
            },
            Op::SetFont {
                font: font.clone(),
                size: Pt(FONT_SIZE),
            },
            Op::ShowText {
                items: vec![TextItem::GlyphIds(line)],
            },
            Op::EndTextSection,
        ]);
        top += metrics.line_height;
    }
    pages.push(new_page(ops));

    Ok(document
        .with_pages(pages)
        .save(&PdfSaveOptions::default(), &mut Vec::new()))
}

/// Métriques de la police au corps [`FONT_SIZE`], en points.
struct FontMetrics<'a> {
    font: ParsedFont,
    kerning: Option<Subtable<'a>>,
    glyph_height: f32,
    line_height: f32,
}

impl<'a> FontMetrics<'a> {
    fn new(bytes: &'a [u8]) -> Result<Self, MiyuExportError> {
        let invalid = |detail: String| MiyuExportError::Io(format!("police invalide : {detail}"));
        let font = ParsedFont::from_bytes(bytes, 0, &mut Vec::new())
            .ok_or_else(|| invalid("lecture impossible".to_string()))?;
        if font.units_per_em == 0 {
            return Err(invalid("unités par cadratin nulles".to_string()));
        }
        let tables = FontRef::new(bytes).map_err(|e| invalid(e.to_string()))?;
        let hhea = tables.hhea().map_err(|e| invalid(e.to_string()))?;
        let scale = FONT_SIZE / f32::from(font.units_per_em);
        let glyph_height =
            (f32::from(hhea.ascender().to_i16()) - f32::from(hhea.descender().to_i16())) * scale;
        // Le crénage est facultatif : première sous-table horizontale de `kern`.
        let kerning = tables.kern().ok().and_then(|kern| {
            kern.subtables()
                .filter_map(Result::ok)
                .find(Subtable::is_horizontal)
        });
        Ok(Self {
            font,
            kerning,
            glyph_height,
            line_height: glyph_height + f32::from(hhea.line_gap().to_i16()) * scale,
        })
    }

    /// Crénage entre deux glyphes, en unités de la police.
    fn kerning(&self, left: u16, right: u16) -> i32 {
        use read_fonts::tables::kern::SubtableKind;
        let (left, right) = (GlyphId::from(left), GlyphId::from(right));
        match self.kerning.as_ref().map(Subtable::kind) {
            Some(Ok(SubtableKind::Format0(table))) => table.kerning(left, right).unwrap_or(0),
            _ => 0,
        }
    }

    /// Glyphes du mot (crénage compris) et sa largeur en points.
    fn shape(&self, word: &str) -> (Vec<Codepoint>, f32) {
        let units_per_em = f32::from(self.font.units_per_em);
        let mut glyphs: Vec<Codepoint> = Vec::new();
        let mut width = 0.0;
        for c in word.chars() {
            let gid = self.font.lookup_glyph_index(u32::from(c)).unwrap_or(0);
            if let Some(previous) = glyphs.last_mut() {
                let kerning = self.kerning(previous.gid, gid) as f32;
                // Un nombre positif de l'opérateur TJ rapproche le glyphe suivant.
                previous.offset = (kerning * -1000.0 / units_per_em).trunc();
                width += kerning;
            }
            width += f32::from(self.font.get_glyph_width(gid).unwrap_or(0));
            glyphs.push(Codepoint::with_cid(gid, 0.0, c.to_string()));
        }
        (glyphs, width * FONT_SIZE / units_per_em)
    }
}

/// Répartit les mots (espace suivante comprise) en lignes d'au plus `max_width` points.
/// Un mot plus large que la page occupe seul sa ligne.
fn wrap(metrics: &FontMetrics<'_>, content: &str, max_width: f32) -> Vec<Vec<Codepoint>> {
    let mut lines = Vec::new();
    let mut line = Vec::new();
    let mut x = 0.0;
    for word in content.split_inclusive(' ') {
        let (glyphs, width) = metrics.shape(word);
        if x + width > max_width && !line.is_empty() {
            lines.push(std::mem::take(&mut line));
            x = 0.0;
        }
        line.extend(glyphs);
        x += width;
    }
    if !line.is_empty() {
        lines.push(line);
    }
    lines
}

fn substitute_template(template: &str, data: &HashMap<String, String>) -> String {
    let mut out = template.to_string();
    for (key, value) in data {
        let placeholder = format!("{{{{{}}}}}", key.trim());
        out = out.replace(&placeholder, value);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Police de test : celle d'une distribution Debian/Ubuntu (absente ailleurs).
    fn police() -> Option<Vec<u8>> {
        std::fs::read("/usr/share/fonts/truetype/liberation/LiberationSans-Regular.ttf").ok()
    }

    #[test]
    fn refuse_sans_mandat() {
        let ctx = GovernedContext::new(String::new(), 0);
        assert!(!ctx.has_mandate());
        assert!(matches!(
            render(&ctx, "x", &HashMap::new()),
            Err(MiyuExportError::NoMandate)
        ));
    }

    #[test]
    fn police_invalide_refusee() {
        assert!(matches!(
            render_with_font(b"pas une police", "x"),
            Err(MiyuExportError::Io(_))
        ));
    }

    #[test]
    fn met_en_lignes_et_en_pages() {
        let Some(octets) = police() else {
            // Sur la CI, la police est installée : son absence ne doit pas passer pour un succès.
            assert!(
                std::env::var_os("CI").is_none(),
                "police Liberation absente"
            );
            return;
        };
        let metrics = FontMetrics::new(&octets).unwrap();
        let largeur = PAGE_WIDTH.into_pt().0;
        let texte = "Lorem ipsum AVATAR ".repeat(600);
        let lignes = wrap(&metrics, &texte, largeur);
        let rendu: String = lignes
            .iter()
            .flatten()
            .filter_map(|g| g.cid.as_deref())
            .collect();
        assert_eq!(rendu, texte, "aucun mot perdu");
        assert!(lignes.len() > 61, "plus d'une page de lignes");
        let pdf = render_with_font(&octets, &texte).unwrap();
        assert!(pdf.starts_with(b"%PDF"));
    }

    #[test]
    fn mot_plus_large_que_la_page_conserve() {
        let Some(octets) = police() else {
            // Sur la CI, la police est installée : son absence ne doit pas passer pour un succès.
            assert!(
                std::env::var_os("CI").is_none(),
                "police Liberation absente"
            );
            return;
        };
        let metrics = FontMetrics::new(&octets).unwrap();
        let texte = format!("avant {} après", "W".repeat(200));
        assert_eq!(
            wrap(&metrics, &texte, PAGE_WIDTH.into_pt().0).len(),
            3,
            "le mot trop long a sa propre ligne"
        );
    }
}
