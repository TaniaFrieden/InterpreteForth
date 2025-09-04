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
fn test_equals_true() {
    let script = "1 1 =";
    let (_output, stack) = run_forth_script(script).unwrap();
    assert_eq!(stack, vec![-1]);
}

#[test]
fn test_equals_false() {
    let script = "1 2 =";
    let (_output, stack) = run_forth_script(script).unwrap();
    assert_eq!(stack, vec![0]);
}

#[test]
fn test_less_true() {
    let script = "1 2 <";
    let (_output, stack) = run_forth_script(script).unwrap();
    assert_eq!(stack, vec![-1]);
}

#[test]
fn test_less_false() {
    let script = "2 1 <";
    let (_output, stack) = run_forth_script(script).unwrap();
    assert_eq!(stack, vec![0]);
}

#[test]
fn test_less_equals() {
    let script = "2 2 <";
    let (_output, stack) = run_forth_script(script).unwrap();
    assert_eq!(stack, vec![0]);
}

#[test]
fn test_more_true() {
    let script = "2 1 >";
    let (_output, stack) = run_forth_script(script).unwrap();
    assert_eq!(stack, vec![-1]);
}

#[test]
fn test_more_false() {
    let script = "1 2 >";
    let (_output, stack) = run_forth_script(script).unwrap();
    assert_eq!(stack, vec![0]);
}

#[test]
fn test_more_equals() {
    let script = "2 2 >";
    let (_output, stack) = run_forth_script(script).unwrap();
    assert_eq!(stack, vec![0]);
}

#[test]
fn test_and_none() {
    let script = "0 0 and";
    let (_output, stack) = run_forth_script(script).unwrap();
    assert_eq!(stack, vec![0]);
}

#[test]
fn test_and_one() {
    let script = "-1 0 and";
    let (_output, stack) = run_forth_script(script).unwrap();
    assert_eq!(stack, vec![0]);
}

#[test]
fn test_and_both() {
    let script = "-1 -1 and";
    let (_output, stack) = run_forth_script(script).unwrap();
    assert_eq!(stack, vec![-1]);
}

#[test]
fn test_or_none() {
    let script = "0 0 or";
    let (_output, stack) = run_forth_script(script).unwrap();
    assert_eq!(stack, vec![0]);
}

#[test]
fn test_or_one() {
    let script = "-1 0 or";
    let (_output, stack) = run_forth_script(script).unwrap();
    assert_eq!(stack, vec![-1]);
}

#[test]
fn test_or_both() {
    let script = "-1 -1 or";
    let (_output, stack) = run_forth_script(script).unwrap();
    assert_eq!(stack, vec![-1]);
}

#[test]
fn test_not_true() {
    let script = "-1 not";
    let (_output, stack) = run_forth_script(script).unwrap();
    assert_eq!(stack, vec![0]);
}

#[test]
fn test_not_false() {
    let script = "0 not";
    let (_output, stack) = run_forth_script(script).unwrap();
    assert_eq!(stack, vec![-1]);
}

#[test]
fn test_not_not() {
    let script = "10 not not";
    let (_output, stack) = run_forth_script(script).unwrap();
    assert_eq!(stack, vec![-1]);
}
