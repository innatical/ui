#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Tone {
    #[default]
    Normal,
    Muted,
    Link,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Look {
    pub bold: bool,
    pub italic: bool,
    pub strike: bool,
    pub mono: bool,
    pub underline: bool,
    pub tone: Tone,
}

#[derive(Clone, PartialEq, Debug)]
pub struct Line {
    pub scale: f32,
    pub runs: Vec<(usize, Look)>,
}

fn runs(looks: &[Look]) -> Vec<(usize, Look)> {
    let mut out: Vec<(usize, Look)> = Vec::new();
    for look in looks {
        match out.last_mut() {
            Some((len, last)) if last == look => *len += 1,
            _ => out.push((1, *look)),
        }
    }
    out
}

fn fence(line: &str) -> bool {
    line.trim_start().starts_with("```") || line.trim_start().starts_with("~~~")
}

pub fn style(text: &str) -> Vec<Line> {
    let mut code = false;
    text.split('\n')
        .map(|line| {
            if fence(line) {
                code = !code;
                let look = Look { mono: true, tone: Tone::Muted, ..Default::default() };
                return Line { scale: 1.0, runs: runs(&vec![look; line.len()]) };
            }
            if code {
                let look = Look { mono: true, ..Default::default() };
                return Line { scale: 1.0, runs: runs(&vec![look; line.len()]) };
            }
            block(line)
        })
        .collect()
}

fn block(line: &str) -> Line {
    let bytes = line.as_bytes();
    let mut looks = vec![Look::default(); line.len()];
    let muted = Look { tone: Tone::Muted, ..Default::default() };
    let hashes = bytes.iter().take_while(|b| **b == b'#').count();
    if (1..=6).contains(&hashes) && bytes.get(hashes) == Some(&b' ') {
        let scale = match hashes {
            1 => 1.9,
            2 => 1.5,
            3 => 1.25,
            _ => 1.0,
        };
        inline(line, hashes + 1, &mut looks);
        for look in &mut looks {
            look.bold = true;
        }
        for look in &mut looks[..=hashes] {
            *look = Look { bold: true, ..muted };
        }
        return Line { scale, runs: runs(&looks) };
    }
    let trimmed = line.trim();
    if trimmed.len() >= 3 && (trimmed.chars().all(|c| c == '-') || trimmed.chars().all(|c| c == '*') || trimmed.chars().all(|c| c == '_')) {
        return Line { scale: 1.0, runs: runs(&vec![muted; line.len()]) };
    }
    if bytes.first() == Some(&b'>') {
        let body = if bytes.get(1) == Some(&b' ') { 2 } else { 1 };
        inline(line, body, &mut looks);
        for look in &mut looks {
            look.italic = true;
            if look.tone == Tone::Normal {
                look.tone = Tone::Muted;
            }
        }
        for look in &mut looks[..body] {
            *look = muted;
        }
        return Line { scale: 1.0, runs: runs(&looks) };
    }
    let indent = bytes.iter().take_while(|b| **b == b' ' || **b == b'\t').count();
    let mut start = 0;
    let rest = &bytes[indent..];
    let marker = match rest {
        [b'-' | b'*' | b'+', b' ', ..] => Some(2),
        _ => {
            let digits = rest.iter().take_while(|b| b.is_ascii_digit()).count();
            (digits > 0 && matches!(rest.get(digits..digits + 2), Some([b'.' | b')', b' ']))).then_some(digits + 2)
        }
    };
    if let Some(width) = marker {
        let mut end = indent + width;
        if matches!(bytes.get(end..end + 4), Some([b'[', b' ' | b'x' | b'X', b']', b' '])) {
            end += 4;
        }
        for look in &mut looks[..end] {
            *look = muted;
        }
        start = end;
    }
    inline(line, start, &mut looks);
    Line { scale: 1.0, runs: runs(&looks) }
}

fn find(bytes: &[u8], from: usize, pattern: &[u8]) -> Option<usize> {
    (from..bytes.len().saturating_sub(pattern.len() - 1)).find(|&i| bytes[i..].starts_with(pattern))
}

fn inline(line: &str, from: usize, looks: &mut [Look]) {
    let bytes = line.as_bytes();
    let muted = |look: &mut Look| look.tone = Tone::Muted;
    let mut i = from;
    while i < bytes.len() {
        match bytes[i] {
            b'`' => {
                if let Some(end) = find(bytes, i + 1, b"`") {
                    for look in &mut looks[i..=end] {
                        look.mono = true;
                    }
                    muted(&mut looks[i]);
                    muted(&mut looks[end]);
                    i = end + 1;
                    continue;
                }
            }
            b'*' | b'_' if bytes.get(i + 1) == Some(&bytes[i]) => {
                let pair = [bytes[i], bytes[i]];
                if let Some(end) = find(bytes, i + 2, &pair).filter(|e| *e > i + 2) {
                    for look in &mut looks[i..end + 2] {
                        look.bold = true;
                    }
                    for at in [i, i + 1, end, end + 1] {
                        muted(&mut looks[at]);
                    }
                    inline_within(line, i + 2, end, looks);
                    i = end + 2;
                    continue;
                }
            }
            b'*' | b'_' => {
                let mark = [bytes[i]];
                let word = bytes[i] == b'*' || i == 0 || !bytes[i - 1].is_ascii_alphanumeric();
                if let Some(end) = find(bytes, i + 1, &mark).filter(|e| *e > i + 1 && word && bytes[i + 1] != b' ') {
                    for look in &mut looks[i..=end] {
                        look.italic = true;
                    }
                    muted(&mut looks[i]);
                    muted(&mut looks[end]);
                    i = end + 1;
                    continue;
                }
            }
            b'~' if bytes.get(i + 1) == Some(&b'~') => {
                if let Some(end) = find(bytes, i + 2, b"~~").filter(|e| *e > i + 2) {
                    for look in &mut looks[i..end + 2] {
                        look.strike = true;
                    }
                    for at in [i, i + 1, end, end + 1] {
                        muted(&mut looks[at]);
                    }
                    i = end + 2;
                    continue;
                }
            }
            b'[' => {
                if let Some(close) = find(bytes, i + 1, b"](") {
                    if let Some(end) = find(bytes, close + 2, b")") {
                        for look in &mut looks[i + 1..close] {
                            look.tone = Tone::Link;
                            look.underline = true;
                        }
                        muted(&mut looks[i]);
                        for look in &mut looks[close..=end] {
                            look.tone = Tone::Muted;
                        }
                        i = end + 1;
                        continue;
                    }
                }
            }
            _ => {}
        }
        i += 1;
    }
}

fn inline_within(line: &str, from: usize, to: usize, looks: &mut [Look]) {
    let inner = &line[..to];
    inline(inner, from, &mut looks[..to]);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn flat(line: &Line) -> Vec<Look> {
        line.runs.iter().flat_map(|(len, look)| std::iter::repeat_n(*look, *len)).collect()
    }

    #[test]
    fn runs_cover_every_byte() {
        for text in ["# Hi **there**", "plain", "- [x] done *now*", "> quote `c`", "", "ünïcödé **b** é"] {
            let lines = style(text);
            let total: usize = lines.iter().map(|l| l.runs.iter().map(|r| r.0).sum::<usize>()).sum::<usize>() + lines.len() - 1;
            assert_eq!(total, text.len(), "{text}");
        }
    }

    #[test]
    fn headings_scale_and_mute_the_marker() {
        let line = &style("## Title")[0];
        assert_eq!(line.scale, 1.5);
        let looks = flat(line);
        assert_eq!(looks[0].tone, Tone::Muted);
        assert!(looks[3].bold);
        assert_eq!(looks[3].tone, Tone::Normal);
    }

    #[test]
    fn inline_marks() {
        let looks = flat(&style("a **b** *c* ~~d~~ `e` [f](g)")[0]);
        let at = |c: char| looks["a **b** *c* ~~d~~ `e` [f](g)".find(c).unwrap()];
        assert!(at('b').bold);
        assert!(at('c').italic);
        assert!(at('d').strike);
        assert!(at('e').mono);
        assert_eq!(at('f').tone, Tone::Link);
        assert_eq!(at('g').tone, Tone::Muted);
        assert_eq!(at('a'), Look::default());
    }

    #[test]
    fn code_fences_are_mono() {
        let lines = style("```\nlet **x** = 1\n```\nafter");
        assert!(flat(&lines[1]).iter().all(|l| l.mono && !l.bold));
        assert!(!flat(&lines[3])[0].mono);
    }

    #[test]
    fn snake_case_is_not_italic() {
        assert!(flat(&style("a_b_c")[0]).iter().all(|l| !l.italic));
    }
}
