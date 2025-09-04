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
fn test_positive_numbers() {
    let script = "1 2 3 4 5";
    let (_output, stack) = run_forth_script(script).unwrap();
    assert_eq!(stack, vec![1, 2, 3, 4, 5]);
}

#[test]
fn test_negative_numbers() {
    let script = "-1 -2 -3 -4 -5";
    let (_output, stack) = run_forth_script(script).unwrap();
    assert_eq!(stack, vec![-1, -2, -3, -4, -5]);
}

#[test]
fn test_add_1() {
    let script = "1 2 +";
    let (_output, stack) = run_forth_script(script).unwrap();
    assert_eq!(stack, vec![3]);
}

#[test]
fn test_add_2() {
    let script = "1 2 3 +";
    let (_output, stack) = run_forth_script(script).unwrap();
    assert_eq!(stack, vec![1, 5]);
}

#[test]
fn test_sub_1() {
    let script = "3 4 -";
    let (_output, stack) = run_forth_script(script).unwrap();
    assert_eq!(stack, vec![-1]);
}

#[test]
fn test_sub_2() {
    let script = "1 12 3 -";
    let (_output, stack) = run_forth_script(script).unwrap();
    assert_eq!(stack, vec![1, 9]);
}

#[test]
fn test_mul_1() {
    let script = "2 4 *";
    let (_output, stack) = run_forth_script(script).unwrap();
    assert_eq!(stack, vec![8]);
}

#[test]
fn test_mul_2() {
    let script = "1 2 3 *";
    let (_output, stack) = run_forth_script(script).unwrap();
    assert_eq!(stack, vec![1, 6]);
}

#[test]
fn test_div_1() {
    let script = "12 3 /";
    let (_output, stack) = run_forth_script(script).unwrap();
    assert_eq!(stack, vec![4]);
}

#[test]
fn test_div_2() {
    let script = "8 3 /";
    let (_output, stack) = run_forth_script(script).unwrap();
    assert_eq!(stack, vec![2]);
}

#[test]
fn test_div_3() {
    let script = "1 12 3 /";
    let (_output, stack) = run_forth_script(script).unwrap();
    assert_eq!(stack, vec![1, 4]);
}

#[test]
fn test_add_sub() {
    let script = "1 2 + 4 -";
    let (_output, stack) = run_forth_script(script).unwrap();
    assert_eq!(stack, vec![-1]);
}

#[test]
fn test_mul_div() {
    let script = "2 4 * 3 /";
    let (_output, stack) = run_forth_script(script).unwrap();
    assert_eq!(stack, vec![2]);
}

#[test]
fn test_mul_add() {
    let script = "1 3 4 * +";
    let (_output, stack) = run_forth_script(script).unwrap();
    assert_eq!(stack, vec![13]);
}

#[test]
fn test_add_mul() {
    let script = "1 3 4 + *";
    let (_output, stack) = run_forth_script(script).unwrap();
    assert_eq!(stack, vec![7]);
}

#[test]
fn test_dup_1() {
    let script = "1 dup";
    let (_output, stack) = run_forth_script(script).unwrap();
    assert_eq!(stack, vec![1, 1]);
}

#[test]
fn test_dup_2() {
    let script = "1 2 dup";
    let (_output, stack) = run_forth_script(script).unwrap();
    assert_eq!(stack, vec![1, 2, 2]);
}

#[test]
fn test_drop_1() {
    let script = "1 drop";
    let (_output, stack) = run_forth_script(script).unwrap();
    assert_eq!(stack, Vec::<i16>::new());
}

#[test]
fn test_drop_2() {
    let script = "1 2 drop";
    let (_output, stack) = run_forth_script(script).unwrap();
    assert_eq!(stack, vec![1]);
}

#[test]
fn test_swap_1() {
    let script = "1 2 swap";
    let (_output, stack) = run_forth_script(script).unwrap();
    assert_eq!(stack, vec![2, 1]);
}

#[test]
fn test_swap_2() {
    let script = "1 2 3 swap";
    let (_output, stack) = run_forth_script(script).unwrap();
    assert_eq!(stack, vec![1, 3, 2]);
}

#[test]
fn test_over_1() {
    let script = "1 2 over";
    let (_output, stack) = run_forth_script(script).unwrap();
    assert_eq!(stack, vec![1, 2, 1]);
}

#[test]
fn test_over_2() {
    let script = "1 2 3 over";
    let (_output, stack) = run_forth_script(script).unwrap();
    assert_eq!(stack, vec![1, 2, 3, 2]);
}

#[test]
fn test_rot_1() {
    let script = "1 2 3 rot";
    let (_output, stack) = run_forth_script(script).unwrap();
    assert_eq!(stack, vec![2, 3, 1]);
}

#[test]
fn test_rot_2() {
    let script = "1 2 3 rot rot rot";
    let (_output, stack) = run_forth_script(script).unwrap();
    assert_eq!(stack, vec![1, 2, 3]);
}

#[test]
fn test_definition_1() {
    let script = ": dup-twice dup dup ;\n1 dup-twice";
    let (_output, stack) = run_forth_script(script).unwrap();
    assert_eq!(stack, vec![1, 1, 1]);
}

#[test]
fn test_definition_2() {
    let script = ": countup 1 2 3 ;\ncountup";
    let (_output, stack) = run_forth_script(script).unwrap();
    assert_eq!(stack, vec![1, 2, 3]);
}

#[test]
fn test_redefinition() {
    let script = ": foo dup ;\n: foo dup dup ;\n1 foo";
    let (_output, stack) = run_forth_script(script).unwrap();
    assert_eq!(stack, vec![1, 1, 1]);
}

#[test]
fn test_shadowing() {
    let script = ": swap dup ;\n1 swap";
    let (_output, stack) = run_forth_script(script).unwrap();
    assert_eq!(stack, vec![1, 1]);
}

#[test]
fn test_shadowing_symbol_1() {
    let script = ": + * ;\n3 4 +";
    let (_output, stack) = run_forth_script(script).unwrap();
    assert_eq!(stack, vec![12]);
}

#[test]
fn test_non_transitive() {
    let script = ": foo 5 ;\n: bar foo ;\n: foo 6 ;\nbar foo";
    let (_output, stack) = run_forth_script(script).unwrap();
    assert_eq!(stack, vec![5, 6]);
}

#[test]
fn test_self_definition() {
    let script = ": foo 10 ;\n: foo foo 1 + ;\nfoo";
    let (_output, stack) = run_forth_script(script).unwrap();
    assert_eq!(stack, vec![11]);
}

#[test]
fn test_case_insensitive_1() {
    let script = "1 DUP Dup dup";
    let (_output, stack) = run_forth_script(script).unwrap();
    assert_eq!(stack, vec![1, 1, 1, 1]);
}

#[test]
fn test_case_insensitive_2() {
    let script = "1 2 3 4 DROP Drop drop";
    let (_output, stack) = run_forth_script(script).unwrap();
    assert_eq!(stack, vec![1]);
}

#[test]
fn test_case_insensitive_3() {
    let script = "1 2 SWAP 3 Swap 4 swap";
    let (_output, stack) = run_forth_script(script).unwrap();
    assert_eq!(stack, vec![2, 3, 4, 1]);
}

#[test]
fn test_case_insensitive_4() {
    let script = "1 2 OVER Over over";
    let (_output, stack) = run_forth_script(script).unwrap();
    assert_eq!(stack, vec![1, 2, 1, 2, 1]);
}

#[test]
fn test_case_insensitive_5() {
    let script = ": foo dup ;\n1 FOO Foo foo";
    let (_output, stack) = run_forth_script(script).unwrap();
    assert_eq!(stack, vec![1, 1, 1, 1]);
}

#[test]
fn test_case_insensitive_6() {
    let script = ": SWAP DUP Dup dup ;\n1 swap";
    let (_output, stack) = run_forth_script(script).unwrap();
    assert_eq!(stack, vec![1, 1, 1, 1]);
}
