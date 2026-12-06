use scraper::{ElementRef, Html, Node};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ChapterBlock {
    TextBlock { text: String, is_bold: bool, is_italic: bool, is_heading: bool },
    ImageBlock { url: String },
}

fn add_text(blocks: &mut Vec<ChapterBlock>, text: &str, bold: bool, italic: bool, heading: bool) {
    let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if text.is_empty() { return; }
    if let Some(ChapterBlock::TextBlock { text: previous, is_bold, is_italic, is_heading }) = blocks.last_mut() {
        if *is_bold == bold && *is_italic == italic && *is_heading == heading {
            if !previous.is_empty() { previous.push(' '); }
            previous.push_str(&text);
            return;
        }
    }
    blocks.push(ChapterBlock::TextBlock { text, is_bold: bold, is_italic: italic, is_heading: heading });
}

fn inline(element: ElementRef<'_>, blocks: &mut Vec<ChapterBlock>, bold: bool, italic: bool, heading: bool) {
    for child in element.children() {
        match child.value() {
            Node::Text(text) => add_text(blocks, text, bold, italic, heading),
            Node::Element(tag) => {
                let name = tag.name();
                if name == "img" {
                    if let Some(url) = tag.attr("src").or_else(|| tag.attr("data-src")) {
                        if !url.trim().is_empty() { blocks.push(ChapterBlock::ImageBlock { url: url.trim().to_string() }); }
                    }
                } else if let Some(child) = ElementRef::wrap(child) {
                    inline(child, blocks, bold || matches!(name, "strong" | "b"), italic || matches!(name, "em" | "i"), heading);
                }
            }
            _ => {}
        }
    }
}

/// Convierte el HTML del capítulo en párrafos e imágenes en el orden original.
pub fn parsear_capitulo(html: &str) -> Vec<ChapterBlock> {
    let document = Html::parse_fragment(html);
    let mut blocks = Vec::new();
    let Ok(content_selector) = scraper::Selector::parse("p, h1, h2, img") else { return blocks; };
    for element in document.select(&content_selector) {
        let name = element.value().name();
        if name == "img" {
            if element.ancestors().filter_map(ElementRef::wrap).any(|parent| matches!(parent.value().name(), "p" | "h1" | "h2")) { continue; }
            if let Some(url) = element.value().attr("src").or_else(|| element.value().attr("data-src")) {
                if !url.trim().is_empty() { blocks.push(ChapterBlock::ImageBlock { url: url.trim().to_string() }); }
            }
            continue;
        }
        // Evita duplicar párrafos anidados al recorrer el selector.
        if element.ancestors().filter_map(ElementRef::wrap).any(|parent| matches!(parent.value().name(), "p" | "h1" | "h2")) { continue; }
        let heading = matches!(name, "h1" | "h2");
        let mut paragraph = Vec::new();
        inline(element, &mut paragraph, false, false, heading);
        blocks.extend(paragraph);
    }
    blocks
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parsea_parrafo_negrita_e_imagen_en_orden() {
        let blocks = parsear_capitulo(r#"<p>Hola <strong>mundo</strong></p><img src="https://ejemplo.test/a.png">"#);
        assert_eq!(blocks, vec![
            ChapterBlock::TextBlock { text: "Hola".into(), is_bold: false, is_italic: false, is_heading: false },
            ChapterBlock::TextBlock { text: "mundo".into(), is_bold: true, is_italic: false, is_heading: false },
            ChapterBlock::ImageBlock { url: "https://ejemplo.test/a.png".into() },
        ]);
    }
}
