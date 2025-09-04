#[cfg(test)]
mod conditionals_tests {
    use tp_0::interpreter::ForthInterpreter;

    fn run_forth_script(script: &str) -> Result<(String, Vec<i16>), String> {
        let mut interpreter = ForthInterpreter::new(128 * 1024);
        interpreter.process_script(script)?;
        Ok((
            interpreter.output().to_string(),
            interpreter.stack_elements().to_vec(),
        ))
    }

    #[test]
    fn test_if_simple() {
        let script = r#"
            : f if 2 then ;
            -1 f
        "#;
        let (_output, stack) = run_forth_script(script).unwrap();
        assert_eq!(stack, vec![2]);
    }

    #[test]
    fn test_if_else() {
        let script = r#"
            : f if 2 else 3 then ;
            -1 f
            0 f
        "#;
        let (_output, stack) = run_forth_script(script).unwrap();
        assert_eq!(stack, vec![2, 3]);
    }

    #[test]
    fn test_nested_if() {
        let script = r#"
            : f
              if
                if 1 else 2 then
              else
                drop 3
              then ;
            -1 -1 f
            0 -1 f
            0 0 f
        "#;
        let (_output, stack) = run_forth_script(script).unwrap();
        assert_eq!(stack, vec![1, 2, 3]);
    }

    #[test]
    fn test_nested_if_else() {
        let script = r#"
            : f
              dup 0 = if
                drop 2
              else dup 1 = if
                drop 3
              else
                drop 4
              then then ;
            0 f
            1 f
            2 f
        "#;
        let (_output, stack) = run_forth_script(script).unwrap();
        assert_eq!(stack, vec![2, 3, 4]);
    }

    #[test]
    fn test_if_non_canonical() {
        let script = r#"
            : f if 10 then ;
            5 f
        "#;
        let (_output, stack) = run_forth_script(script).unwrap();
        assert_eq!(stack, vec![10]);
    }
}
