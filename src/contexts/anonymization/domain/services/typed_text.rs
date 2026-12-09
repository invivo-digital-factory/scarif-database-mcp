use super::detect::detect_spans;

pub fn typed_text(text: &str) -> String {
    let mut spans = detect_spans(text);
    spans.sort_by_key(|span| span.start);
    let mut output = String::with_capacity(text.len());
    let mut cursor = 0;
    for span in spans {
        if span.start < cursor {
            continue;
        }
        output.push_str(&text[cursor..span.start]);
        output.push_str(&span.kind.as_str().to_uppercase());
        cursor = span.end;
    }
    output.push_str(&text[cursor..]);
    output
}
