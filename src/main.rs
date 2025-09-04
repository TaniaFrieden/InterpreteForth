//! Punto de entrada del intérprete Forth.

use std::env;
use std::fs;
use std::process::ExitCode;
use tp_0::interpreter::ForthInterpreter;

/// Parsea los argumentos de la línea de comandos.
fn parse_args() -> Result<(String, usize), String> {
    let mut args = env::args().skip(1);
    let forth_file = args
        .next()
        .ok_or_else(|| String::from("Falta ruta de archivo .fth"))?;
    let mut stack_size_bytes: usize = 128 * 1024;
    if let Some(arg2) = args.next() {
        if let Some(size_str) = arg2.strip_prefix("stack-size=") {
            stack_size_bytes = size_str
                .parse::<usize>()
                .map_err(|_| String::from("Error parseando stack-size"))?;
        }
    }
    Ok((forth_file, stack_size_bytes))
}

/// Lee el contenido del script a partir de un archivo.
fn read_script(file: &str) -> Result<String, String> {
    fs::read_to_string(file).map_err(|_| format!("No se pudo leer el archivo {}", file))
}

/// Guarda el contenido de la pila en un archivo.
fn save_stack_to_file(filename: &str, elements: &[i16]) -> Result<(), String> {
    let mut s = String::new();
    for (i, val) in elements.iter().enumerate() {
        if i > 0 {
            s.push(' ');
        }
        s.push_str(&val.to_string());
    }
    fs::write(filename, s).map_err(|_| format!("No se pudo escribir el archivo {}", filename))
}

/// Ejecuta el intérprete y retorna la salida y la pila.
fn run_interpreter(script: &str, stack_size_bytes: usize) -> Result<(String, Vec<i16>), String> {
    let mut interpreter = ForthInterpreter::new(stack_size_bytes);
    interpreter.process_script(script)?;
    Ok((
        String::from(interpreter.output()),
        interpreter.stack_elements().to_vec(),
    ))
}
fn run() -> Result<(), String> {
    let (forth_file, stack_size_bytes) = parse_args()?;
    let script = read_script(&forth_file)?;
    let (output, stack) = run_interpreter(&script, stack_size_bytes)?;
    println!("{}", output);
    save_stack_to_file("stack.fth", &stack)?;
    Ok(())
}
fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{}", e);
            ExitCode::FAILURE
        }
    }
}
