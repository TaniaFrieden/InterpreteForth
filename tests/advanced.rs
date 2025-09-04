#[cfg(test)]
mod advanced_tests {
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
    fn test_unit_computation_1() {
        let script = r#"
            : meter 100 * ;
            : decimeter 10 * ;
            : centimeter 1 * ;
            1 meter 5 decimeter 2 centimeter + +
        "#;
        let (output, stack) = run_forth_script(script).unwrap();
        // Se espera que la pila final sea [152] y sin salida.
        assert_eq!(stack, vec![152]);
        assert_eq!(output.trim(), "");
    }

    #[test]
    fn test_unit_computation_2() {
        let script = r#"
            : seconds 1 * ;
            : minutes 60 * seconds ;
            : hours 60 * minutes ;
            2 hours 13 minutes 5 seconds + +
        "#;
        let (output, stack) = run_forth_script(script).unwrap();
        assert_eq!(stack, vec![7985]);
        assert_eq!(output.trim(), "");
    }

    #[test]
    fn test_constant_summation() {
        let script = r#"
            : one1 1 ;
            : one2 one1 one1 ;
            : one4 one2 one2 ;
            : one8 one4 one4 ;
            : one16 one8 one8 ;
            : add1 + ;
            : add2 add1 add1 ;
            : add4 add2 add2 ;
            : add8 add4 add4 ;
            : add16 add8 add8 ;
            0
            one16
            add16
        "#;
        let (output, stack) = run_forth_script(script).unwrap();
        assert_eq!(stack, vec![16]);
        assert_eq!(output.trim(), "");
    }

    #[test]
    fn test_linear_summation() {
        let script = r#"
            : next1 dup 1 + ;
            : next2 next1 next1 ;
            : next4 next2 next2 ;
            : next8 next4 next4 ;
            : next16 next8 next8 ;
            : add1 + ;
            : add2 add1 add1 ;
            : add4 add2 add2 ;
            : add8 add4 add4 ;
            : add16 add8 add8 ;
            0
            next16
            add16
        "#;
        let (output, stack) = run_forth_script(script).unwrap();
        assert_eq!(stack, vec![136]);
        assert_eq!(output.trim(), "");
    }

    #[test]
    fn test_geometric_summation() {
        let script = r#"
            : next1 dup 2 * ;
            : next2 next1 next1 ;
            : next4 next2 next2 ;
            : next8 next4 next4 ;
            : add1 + ;
            : add2 add1 add1 ;
            : add4 add2 add2 ;
            : add8 add4 add4 ;
            1
            next8
            add8
        "#;
        let (output, stack) = run_forth_script(script).unwrap();
        assert_eq!(stack, vec![511]);
        assert_eq!(output.trim(), "");
    }

    #[test]
    fn test_power_of_2() {
        let script = r#"
            : next1 dup 2 * ;
            : next2 next1 next1 ;
            : next4 next2 next2 ;
            : mul1 * ;
            : mul2 mul1 mul1 ;
            : mul4 mul2 mul2 ;
            1
            next4
            mul4
        "#;
        let (output, stack) = run_forth_script(script).unwrap();
        assert_eq!(stack, vec![1024]);
        assert_eq!(output.trim(), "");
    }

    #[test]
    fn test_digit_to_string() {
        let script = r#"
            : f
              dup 0 = if
                drop ." zero"
              else dup 1 = if
                drop ." one"
              else dup 2 = if
                drop ." two"
              then then then ;
            0 f cr
            1 f cr
            2 f 
        "#;
        let (output, stack) = run_forth_script(script).unwrap();
        assert_eq!(output.trim(), "zero\none\ntwo");
        assert_eq!(stack, vec![]);
    }
}
