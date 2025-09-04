#[cfg(test)]
mod printing_tests {
    use tp_0::interpreter::ForthInterpreter;

    /// Ejecuta el script Forth y retorna (output, stack).
    fn run_forth_script(script: &str) -> Result<(String, Vec<i16>), String> {
        let mut interpreter = ForthInterpreter::new(128 * 1024);
        interpreter.process_script(script)?;
        Ok((
            interpreter.output().to_string(),
            interpreter.stack_elements().to_vec(),
        ))
    }

    #[test]
    fn test_dot_without_leftover() {
        let script = "1 2\n. .";
        let (output, stack) = run_forth_script(script).unwrap();
        // Se espera que se imprima "2 1" (los prints se separan con un espacio)
        assert_eq!(output.trim_end(), "2 1");
        assert_eq!(stack, vec![]);
    }

    #[test]
    fn test_dot_with_leftover() {
        let script = "1 2 3 4 5\n. . .";
        let (output, stack) = run_forth_script(script).unwrap();
        // Se espera "5 4 3" y que queden [1, 2] en la pila.
        assert_eq!(output.trim_end(), "5 4 3");
        assert_eq!(stack, vec![1, 2]);
    }

    #[test]
    fn test_cr_1() {
        let script = "cr";
        let (output, stack) = run_forth_script(script).unwrap();
        // Se espera un salto de línea
        assert_eq!(output, "\n");
        assert_eq!(stack, vec![]);
    }

    #[test]
    fn test_cr_2() {
        let script = "cr cr";
        let (output, stack) = run_forth_script(script).unwrap();
        // Se espera dos saltos de línea
        assert_eq!(output, "\n\n");
        assert_eq!(stack, vec![]);
    }

    #[test]
    fn test_dot_and_cr() {
        let script = "1 .\ncr\ncr\n2 .";
        let (output, stack) = run_forth_script(script).unwrap();
        // Se espera "1\n\n2" (sin espacios adicionales)
        assert_eq!(output.trim_end(), "1\n\n2");
        assert_eq!(stack, vec![]);
    }

    #[test]
    fn test_emit_uppercase() {
        let script = "65 emit";
        let (output, stack) = run_forth_script(script).unwrap();
        assert_eq!(output, "A");
        assert_eq!(stack, vec![]);
    }

    #[test]
    fn test_emit_lowercase() {
        let script = "97 emit";
        let (output, stack) = run_forth_script(script).unwrap();
        assert_eq!(output, "a");
        assert_eq!(stack, vec![]);
    }

    #[test]
    fn test_emit_multiple() {
        let script = "68 67 66 65\nemit emit emit emit";
        let (output, stack) = run_forth_script(script).unwrap();
        // Según la especificación, cada operación de output se separa por un espacio
        assert_eq!(output.trim_end(), "A B C D");
        assert_eq!(stack, vec![]);
    }

    #[test]
    fn test_dot_quote_hello_world() {
        let script = ".\" hello world\"";
        let (output, stack) = run_forth_script(script).unwrap();
        assert_eq!(output, "hello world");
        assert_eq!(stack, vec![]);
    }

    #[test]
    fn test_dot_quote_multiple_whitespace() {
        let script = ".\"hello      world!\"";
        let (output, stack) = run_forth_script(script).unwrap();
        assert_eq!(output, "hello      world!");
        assert_eq!(stack, vec![]);
    }

    #[test]
    fn test_dot_quote_multiples() {
        let script = ".\" hello\"\n.\" world\"";
        let (output, stack) = run_forth_script(script).unwrap();
        // Se espera que los outputs se separen con un espacio
        assert_eq!(output, "hello world");
        assert_eq!(stack, vec![]);
    }

    #[test]
    fn test_dot_quote_and_cr() {
        let script = ".\" hello\"\ncr\n.\" world\"";
        let (output, stack) = run_forth_script(script).unwrap();
        // Se espera que se imprima "hello" seguido de un salto de línea y luego "world"
        assert_eq!(output, "hello\nworld");
        assert_eq!(stack, vec![]);
    }
}
