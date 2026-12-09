use scraper::{ElementRef, Html, Node};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ChapterBlock {
    TextBlock { text: String, is_bold: bool, is_italic: bool, is_heading: bool },
    ImageBlock { url: String },
}

fn clean_text(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn append_text(out: &mut String, value: &str) {
    let value = clean_text(value);
    if value.is_empty() { return; }
    if !out.is_empty() { out.push(' '); }
    out.push_str(&value);
}

fn paragraph_text(element: ElementRef<'_>) -> String {
    clean_text(&element.text().collect::<Vec<_>>().join(" "))
}

fn push_text(blocks: &mut Vec<ChapterBlock>, text: String, heading: bool) {
    if !text.trim().is_empty() {
        blocks.push(ChapterBlock::TextBlock { text, is_bold: heading, is_italic: false, is_heading: heading });
    }
}

fn walk(element: ElementRef<'_>, blocks: &mut Vec<ChapterBlock>) {
    let name = element.value().name();
    if name == "img" {
        if let Some(url) = element.value().attr("src").or_else(|| element.value().attr("data-src")) {
            if !url.trim().is_empty() { blocks.push(ChapterBlock::ImageBlock { url: url.trim().to_string() }); }
        }
        return;
    }
    let is_block = matches!(name, "p" | "h1" | "h2" | "div");
    if is_block {
        let mut text = String::new();
        for child in element.children() {
            if let Some(child_element) = ElementRef::wrap(child) {
                if child_element.value().name() == "img" {
                    push_text(blocks, std::mem::take(&mut text), matches!(name, "h1" | "h2"));
                    walk(child_element, blocks);
                } else if matches!(child_element.value().name(), "p" | "h1" | "h2" | "div") {
                    push_text(blocks, std::mem::take(&mut text), matches!(name, "h1" | "h2"));
                    walk(child_element, blocks);
                } else {
                    append_text(&mut text, &paragraph_text(child_element));
                }
            } else if let Node::Text(value) = child.value() { append_text(&mut text, value); }
        }
        push_text(blocks, text, matches!(name, "h1" | "h2"));
    } else {
        for child in element.children() {
            if let Some(child) = ElementRef::wrap(child) { walk(child, blocks); }
        }
    }
}

/// Convierte el HTML del capítulo en bloques de párrafo e imágenes en su orden original.
pub fn parsear_capitulo(html: &str) -> Vec<ChapterBlock> {
    let document = Html::parse_fragment(html);
    let mut blocks = Vec::new();
    for child in document.root_element().children() {
        if let Some(element) = ElementRef::wrap(child) { walk(element, &mut blocks); }
    }
    blocks
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn separa_parrafos_y_preserva_imagen_en_orden() {
        let blocks = parsear_capitulo(r#"<p>Hola <strong>mundo</strong></p><p>Otro<br>párrafo</p><img src="https://ejemplo.test/a.png">"#);
        assert_eq!(blocks, vec![
            ChapterBlock::TextBlock { text: "Hola mundo".into(), is_bold: false, is_italic: false, is_heading: false },
            ChapterBlock::TextBlock { text: "Otro\npárrafo".into(), is_bold: false, is_italic: false, is_heading: false },
            ChapterBlock::ImageBlock { url: "https://ejemplo.test/a.png".into() },
        ]);
    }
}
