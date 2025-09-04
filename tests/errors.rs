#[cfg(test)]
mod error_tests {
    use tp_0::interpreter::ForthInterpreter;

    /// Ejecuta el script Forth y captura:
    /// - el contenido de salida acumulado (output_buffer)
    /// - el estado final de la pila
    ///
    /// Si ocurre un error durante la ejecución, se concatena al output el mensaje de error (seguido de "\n").
    /// El parámetro `stack_size` es opcional (por defecto se usan 128 KB).
    fn run_forth_script_capture(script: &str, stack_size: Option<usize>) -> (String, Vec<i16>) {
        let stack_size = stack_size.unwrap_or(128 * 1024);
        let mut interpreter = ForthInterpreter::new(stack_size);
        let result = interpreter.process_script(script);
        let output = interpreter.output().to_string();
        let stack = interpreter.stack_elements().to_vec();
        match result {
            Ok(()) => (output, stack),
            Err(e) => (format!("{}{}\n", output, e), stack),
        }
    }

    #[test]
    fn test_underflow_1() {
        let script = "+";
        let (output, stack) = run_forth_script_capture(script, None);
        assert_eq!(output, "stack-underflow\n");
        assert_eq!(stack, vec![]);
    }

    #[test]
    fn test_underflow_2() {
        let script = "1 +";
        let (output, stack) = run_forth_script_capture(script, None);
        assert_eq!(output, "stack-underflow\n");
        assert_eq!(stack, vec![]);
    }

    #[test]
    fn test_underflow_3() {
        let script = "-";
        let (output, stack) = run_forth_script_capture(script, None);
        assert_eq!(output, "stack-underflow\n");
        assert_eq!(stack, vec![]);
    }

    #[test]
    fn test_underflow_4() {
        let script = "1 -";
        let (output, stack) = run_forth_script_capture(script, None);
        assert_eq!(output, "stack-underflow\n");
        assert_eq!(stack, vec![]);
    }

    #[test]
    fn test_underflow_5() {
        let script = "*";
        let (output, stack) = run_forth_script_capture(script, None);
        assert_eq!(output, "stack-underflow\n");
        assert_eq!(stack, vec![]);
    }

    #[test]
    fn test_underflow_6() {
        let script = "1 *";
        let (output, stack) = run_forth_script_capture(script, None);
        assert_eq!(output, "stack-underflow\n");
        assert_eq!(stack, vec![]);
    }

    #[test]
    fn test_underflow_7() {
        let script = "/";
        let (output, stack) = run_forth_script_capture(script, None);
        assert_eq!(output, "stack-underflow\n");
        assert_eq!(stack, vec![]);
    }

    #[test]
    fn test_underflow_8() {
        let script = "1 /";
        let (output, stack) = run_forth_script_capture(script, None);
        assert_eq!(output, "stack-underflow\n");
        assert_eq!(stack, vec![]);
    }

    #[test]
    fn test_underflow_9() {
        let script = "dup";
        let (output, stack) = run_forth_script_capture(script, None);
        assert_eq!(output, "stack-underflow\n");
        assert_eq!(stack, vec![]);
    }

    #[test]
    fn test_underflow_10() {
        let script = "drop";
        let (output, stack) = run_forth_script_capture(script, None);
        assert_eq!(output, "stack-underflow\n");
        assert_eq!(stack, vec![]);
    }

    #[test]
    fn test_underflow_11() {
        let script = "swap";
        let (output, stack) = run_forth_script_capture(script, None);
        assert_eq!(output, "stack-underflow\n");
        assert_eq!(stack, vec![]);
    }

    #[test]
    fn test_underflow_12() {
        let script = "1 swap";
        let (output, stack) = run_forth_script_capture(script, None);
        assert_eq!(output, "stack-underflow\n");
        assert_eq!(stack, vec![]);
    }

    #[test]
    fn test_underflow_13() {
        let script = "over";
        let (output, stack) = run_forth_script_capture(script, None);
        assert_eq!(output, "stack-underflow\n");
        assert_eq!(stack, vec![]);
    }

    #[test]
    fn test_underflow_14() {
        let script = "1 over";
        let (output, stack) = run_forth_script_capture(script, None);
        assert_eq!(output, "stack-underflow\n");
        assert_eq!(stack, vec![]);
    }

    #[test]
    fn test_division_by_zero() {
        let script = "4 0 /";
        let (output, stack) = run_forth_script_capture(script, None);
        assert_eq!(output, "division-by-zero\n");
        assert_eq!(stack, vec![]);
    }

    #[test]
    fn test_invalid_word_1() {
        let script = ": 1 2 ;";
        let (output, stack) = run_forth_script_capture(script, None);
        assert_eq!(output, "invalid-word\n");
        assert_eq!(stack, vec![]);
    }

    #[test]
    fn test_invalid_word_2() {
        let script = ": -1 2 ;";
        let (output, stack) = run_forth_script_capture(script, None);
        assert_eq!(output, "invalid-word\n");
        assert_eq!(stack, vec![]);
    }

    #[test]
    fn test_unknown_word() {
        let script = "foo";
        let (output, stack) = run_forth_script_capture(script, None);
        assert_eq!(output, "?\n");
        assert_eq!(stack, vec![]);
    }

    #[test]
    fn test_limited_stack() {
        // Para este test se usa un stack muy pequeño: 10 bytes => capacidad = 5 elementos.
        let script = "1 2 3 4 5\n. cr 5 6";
        let (output, stack) = run_forth_script_capture(script, Some(10));
        assert_eq!(output, "5\nstack-overflow\n");
        assert_eq!(stack, vec![1, 2, 3, 4, 5]);
    }
}
