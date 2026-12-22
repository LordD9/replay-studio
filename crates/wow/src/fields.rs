/// The comma separated fields of one log line. A comma inside a `"quoted name"`, a `[list]` or a `(tuple)` does not
/// split; the field keeps its quotes and brackets.
pub(crate) struct Fields<'a> {
    rest: Option<&'a str>,
}

impl<'a> Fields<'a> {
    pub(crate) fn new(line: &'a str) -> Self {
        Fields { rest: Some(line) }
    }
}

impl<'a> Iterator for Fields<'a> {
    type Item = &'a str;

    fn next(&mut self) -> Option<&'a str> {
        let rest = self.rest?;
        let (mut quoted, mut depth) = (false, 0u32);
        for (i, b) in rest.bytes().enumerate() {
            match b {
                b'"' => quoted = !quoted,
                b'[' | b'(' if !quoted => depth += 1,
                b']' | b')' if !quoted => depth = depth.saturating_sub(1),
                b',' if !quoted && depth == 0 => {
                    self.rest = Some(&rest[i + 1..]);
                    return Some(&rest[..i]);
                }
                _ => {}
            }
        }
        self.rest = None;
        Some(rest)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splits_on_top_level_commas_only() {
        let line = r#"SPELL_DAMAGE,Player-1,"Name, Jr-Realm-EU",0x511,[(1,2,3),(4,5,6)],(0,0),nil"#;
        let f: Vec<_> = Fields::new(line).collect();
        assert_eq!(
            f,
            ["SPELL_DAMAGE", "Player-1", r#""Name, Jr-Realm-EU""#, "0x511", "[(1,2,3),(4,5,6)]", "(0,0)", "nil"]
        );
    }

    #[test]
    fn keeps_empty_fields() {
        assert_eq!(Fields::new("a,,b,").collect::<Vec<_>>(), ["a", "", "b", ""]);
    }
}
