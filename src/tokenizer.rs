//! Módulo que tokeniza el script Forth.

use crate::words::ForthDictionary;
/// Procesa el script línea a línea y retorna los tokens.
pub fn tokenize_forth_script(script: &str) -> Vec<String> {
    let mut tokens = Vec::new();
    for line in script.lines() {
        let line_no_comment = cut_comment(line);
        parse_line(line_no_comment, &mut tokens);
    }
    tokens
}

fn cut_comment(line: &str) -> &str {
    if let Some(idx) = line.find('\\') {
        &line[..idx]
    } else {
        line
    }
}

fn parse_line(line: &str, tokens: &mut Vec<String>) {
    let chars: Vec<char> = line.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        while i < chars.len() && chars[i].is_whitespace() {
            i += 1;
        }
        if i >= chars.len() {
            break;
        }
        if chars[i] == '.' && i + 1 < chars.len() && chars[i + 1] == '"' {
            let start = i;
            i += 2;
            while i < chars.len() {
                if chars[i] == '"' {
                    i += 1;
                    break;
                }
                i += 1;
            }
            let token: String = chars[start..i].iter().collect();
            tokens.push(token);
        } else {
            let start = i;
            while i < chars.len() && !chars[i].is_whitespace() {
                i += 1;
            }
            let token: String = chars[start..i].iter().collect();
            tokens.push(token);
        }
    }
}
/// Expande un token
///
/// - Si el token es numérico o corresponde a un built‑in o literal, se devuelve tal cual.
/// - Si el token es la misma que la palabra que se está definiendo y existe una definición previa,
///   se inyecta esa definición (si consta de un token).
/// - Si el token corresponde a otra palabra definida y su definición consta de un único token,
///   se inyecta ese token.
/// - En otro caso se devuelve el token sin cambios.
pub fn expand_token(token: &str, current_word: &str, dict: &mut ForthDictionary) -> Vec<String> {
    let token_trim = token.trim();
    if token_trim.parse::<i16>().is_ok() {
        return vec![String::from(token_trim)];
    }
    let token_up = token_trim.to_uppercase();
    let builtins = [
        "+", "-", "*", "/", "=", "<", ">", "AND", "OR", "NOT", "DUP", "DROP", "SWAP", "OVER",
        "ROT", "CR", ".", "EMIT", "IF", "ELSE", "THEN",
    ];
    if builtins.contains(&token_up.as_str()) || token_trim.starts_with(".\"") {
        return vec![String::from(token_trim)];
    }
    if token_up == current_word {
        if let Some(prev_def) = dict.get_word(&token_up) {
            if prev_def.len() == 1 {
                return vec![String::from(&prev_def[0])];
            }
        }
        return vec![String::from(token_trim)];
    }
    if let Some(prev_def) = dict.get_word(&token_up) {
        if prev_def.len() == 1 {
            return vec![String::from(&prev_def[0])];
        }
    }
    vec![String::from(token_trim)]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::words::ForthDictionary;
    #[test]
    fn test_tokenize_simple() {
        let script = "1 2 3";
        let tokens = tokenize_forth_script(script);
        assert_eq!(tokens, vec!["1", "2", "3"]);
    }

    #[test]
    fn test_tokenize_with_comment() {
        let script = "1 2 3 \\ this is a comment";
        let tokens = tokenize_forth_script(script);
        assert_eq!(tokens, vec!["1", "2", "3"]);
    }

    #[test]
    fn test_tokenize_literal() {
        let script = ".\" hello world\"";
        let tokens = tokenize_forth_script(script);
        assert_eq!(tokens, vec![String::from(".\" hello world\"")]);
    }

    #[test]
    fn test_tokenize_mixed() {
        let script = "1 .\" hello world\" 2";
        let tokens = tokenize_forth_script(script);
        assert_eq!(tokens, vec!["1", ".\" hello world\"", "2"]);
    }

    #[test]
    fn test_expand_numeric() {
        let mut dict = ForthDictionary::new();
        let result = expand_token("42", "FOO", &mut dict);
        assert_eq!(result, vec![String::from("42")]);
    }

    #[test]
    fn test_expand_builtin() {
        let mut dict = ForthDictionary::new();
        let result = expand_token("+", "FOO", &mut dict);
        assert_eq!(result, vec![String::from("+")]);
    }

    #[test]
    fn test_expand_self_reference_with_definition() {
        let mut dict = ForthDictionary::new();
        dict.insert_word("FOO", vec![String::from("5")]);
        let result = expand_token("foo", "FOO", &mut dict);
        assert_eq!(result, vec![String::from("5")]);
    }

    #[test]
    fn test_expand_other_word_with_definition() {
        let mut dict = ForthDictionary::new();
        dict.insert_word("BAR", vec![String::from("A")]);
        let result = expand_token("bar", "FOO", &mut dict);
        assert_eq!(result, vec![String::from("A")]);
    }

    #[test]
    fn test_expand_no_definition() {
        let mut dict = ForthDictionary::new();
        let result = expand_token("baz", "FOO", &mut dict);
        assert_eq!(result, vec![String::from("baz")]);
    }
}
