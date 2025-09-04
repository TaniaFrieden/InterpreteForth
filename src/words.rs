//! Módulo del diccionario de palabras Forth.

use std::collections::HashMap;

/// Representa el diccionario de palabras (case-insensitive).
pub struct ForthDictionary {
    map: HashMap<String, Vec<String>>,
}

impl ForthDictionary {
    /// Crea un diccionario vacío.
    pub fn new() -> Self {
        ForthDictionary {
            map: HashMap::new(),
        }
    }

    /// Inserta una nueva palabra con su definición.
    pub fn insert_word(&mut self, name: &str, tokens: Vec<String>) {
        let key = name.to_uppercase();
        self.map.insert(key, tokens);
    }

    /// Retorna la definición de una palabra, si existe.
    pub fn get_word(&self, name: &str) -> Option<&Vec<String>> {
        let key = name.to_uppercase();
        self.map.get(&key)
    }

    /// Extrae la definición de una palabra sin clonarla.
    pub fn take_word(&mut self, name: &str) -> Option<Vec<String>> {
        let key = name.to_uppercase();
        self.map.remove(&key)
    }
}

impl Default for ForthDictionary {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new_dictionary_empty() {
        let dict = ForthDictionary::new();
        assert!(dict.get_word("anyword").is_none());
    }

    #[test]
    fn test_default_dictionary() {
        let dict = ForthDictionary::default();
        assert!(dict.get_word("anything").is_none());
    }

    #[test]
    fn test_insert_and_get_word() {
        let mut dict = ForthDictionary::new();
        dict.insert_word("foo", vec![String::from("1"), String::from("2")]);
        let def = dict.get_word("foo").unwrap();
        assert_eq!(def, &vec![String::from("1"), String::from("2")]);
    }

    #[test]
    fn test_case_insensitivity() {
        let mut dict = ForthDictionary::new();
        dict.insert_word("Foo", vec![String::from("A")]);
        let def1 = dict.get_word("foo").unwrap();
        let def2 = dict.get_word("FOO").unwrap();
        let def3 = dict.get_word("fOo").unwrap();
        assert_eq!(def1, def2);
        assert_eq!(def2, def3);
    }

    #[test]
    fn test_take_word() {
        let mut dict = ForthDictionary::new();
        dict.insert_word("bar", vec![String::from("3"), String::from("4")]);
        let taken = dict.take_word("BAR").unwrap();
        assert_eq!(taken, vec![String::from("3"), String::from("4")]);
        assert!(dict.get_word("bar").is_none());
    }

    #[test]
    fn test_overwrite_word() {
        let mut dict = ForthDictionary::new();
        dict.insert_word("baz", vec![String::from("5")]);
        dict.insert_word("baz", vec![String::from("6")]);
        let def = dict.get_word("BAZ").unwrap();
        assert_eq!(def, &vec![String::from("6")]);
    }
}
