//! Módulo principal del intérprete Forth.

use crate::stack::ForthStack;
use crate::tokenizer::expand_token;
use crate::tokenizer::tokenize_forth_script;
use crate::words::ForthDictionary;

/// Representa el intérprete Forth.
pub struct ForthInterpreter {
    stack: ForthStack,
    dict: ForthDictionary,
    output_buffer: String,
    in_definition_mode: bool,
    current_def_tokens: Vec<String>,
}

impl ForthInterpreter {
    /// Crea un nuevo intérprete con una pila de "stack_size_bytes".
    pub fn new(stack_size_bytes: usize) -> Self {
        ForthInterpreter {
            stack: ForthStack::new(stack_size_bytes),
            dict: ForthDictionary::new(),
            output_buffer: String::new(),
            in_definition_mode: false,
            current_def_tokens: Vec::new(),
        }
    }

    /// Procesa el script Forth, tokenizándolo y ejecutando cada token.
    pub fn process_script(&mut self, script: &str) -> Result<(), String> {
        let tokens = tokenize_forth_script(script);
        let mut i = 0;
        while i < tokens.len() {
            if self.in_definition_mode && tokens[i].trim().to_uppercase() != ";" {
                self.current_def_tokens.push(String::from(&tokens[i]));
                i += 1;
                continue;
            }
            match self.execute_token(&tokens, &mut i) {
                Ok(()) => {}
                Err(e) if e == "stack-overflow" => {
                    while self.output_buffer.ends_with(' ') {
                        self.output_buffer.pop();
                    }
                    return Err(e);
                }
                Err(e) => {
                    self.stack.clear();
                    return Err(e);
                }
            }
        }
        Ok(())
    }

    /// Devuelve el contenido de salida generado.
    pub fn output(&self) -> &str {
        &self.output_buffer
    }

    /// Retorna los elementos actuales de la pila.
    pub fn stack_elements(&self) -> &[i16] {
        self.stack.elements()
    }

    fn execute_token(&mut self, tokens: &[String], i: &mut usize) -> Result<(), String> {
        let tk_orig = &tokens[*i];
        let tk_up = tk_orig.to_uppercase();
        match tk_up.as_str() {
            ":" => {
                self.start_definition()?;
                *i += 1;
            }
            ";" => {
                self.end_definition()?;
                *i += 1;
            }
            "IF" => self.forth_if(tokens, i)?,
            "THEN" => {
                *i += 1;
                return Ok(());
            }
            _ => {
                self.dispatch_token(&tk_up, tk_orig)?;
                *i += 1;
            }
        }
        Ok(())
    }

    fn dispatch_token(&mut self, tk_up: &str, tk_orig: &str) -> Result<(), String> {
        if self.dict.get_word(tk_up).is_some() {
            return self.execute_word(tk_up);
        }
        match tk_up {
            "+" => self.binary_op(|a, b| a.wrapping_add(b)),
            "-" => self.binary_op(|a, b| a.wrapping_sub(b)),
            "*" => self.binary_op(|a, b| a.wrapping_mul(b)),
            "/" => self.div_op(),
            "=" => self.binary_op_bool(|a, b| if a == b { -1 } else { 0 }),
            "<" => self.binary_op_bool(|a, b| if a < b { -1 } else { 0 }),
            ">" => self.binary_op_bool(|a, b| if a > b { -1 } else { 0 }),
            "AND" => self.binary_op(|a, b| a & b),
            "OR" => self.binary_op(|a, b| a | b),
            "NOT" => self.unary_op(|a| if a == 0 { -1 } else { 0 }),
            "DUP" => self.dup(),
            "DROP" => self.drop(),
            "SWAP" => self.swap(),
            "OVER" => self.over(),
            "ROT" => self.rot(),
            "CR" => {
                self.output_buffer.push('\n');
                Ok(())
            }
            "." => self.dot(),
            "EMIT" => self.emit_char(),
            _ if tk_orig.starts_with(".\"") => self.print_string_literal(tk_orig),
            _ => self.execute_num_or_word(String::from(tk_up)),
        }
    }

    fn execute_num_or_word(&mut self, tk_up: String) -> Result<(), String> {
        let token = tk_up.trim();
        if let Ok(num) = token.parse::<i16>() {
            self.stack.push(num)
        } else {
            self.execute_word(token)
        }
    }

    fn start_definition(&mut self) -> Result<(), String> {
        if self.in_definition_mode {
            return Err(String::from("Ya estás definiendo una palabra"));
        }
        self.in_definition_mode = true;
        self.current_def_tokens.clear();
        Ok(())
    }

    /// Finaliza la definición de una palabra, expandiendo cada token (un nivel) y "congelando" la definición.
    pub fn end_definition(&mut self) -> Result<(), String> {
        if !self.in_definition_mode {
            return Err(String::from("No se ha iniciado definición :"));
        }
        let mut drained = self.current_def_tokens.drain(..);
        let name_str = drained
            .next()
            .ok_or_else(|| String::from("invalid-word"))?
            .trim()
            .to_uppercase();
        if name_str.parse::<i16>().is_ok() {
            return Err(String::from("invalid-word"));
        }
        let raw_tokens: Vec<String> = drained.collect();
        let expanded_tokens = raw_tokens
            .iter()
            .flat_map(|token| expand_token(token, &name_str, &mut self.dict))
            .collect::<Vec<String>>();
        self.dict.insert_word(&name_str, expanded_tokens);
        self.in_definition_mode = false;
        Ok(())
    }

    /// Ejecuta la definición de una palabra.
    pub fn execute_word(&mut self, name: &str) -> Result<(), String> {
        let key = name.trim().to_uppercase();
        let tokens = self.dict.take_word(&key).ok_or_else(|| String::from("?"))?;
        let mut idx = 0;
        while idx < tokens.len() {
            self.execute_token(&tokens, &mut idx)?;
        }
        self.dict.insert_word(&key, tokens);
        Ok(())
    }

    
    pub fn print_string_literal(&mut self, original: &str) -> Result<(), String> {
        if let Some(sub) = original.strip_prefix(".\"") {
            if let Some(end_quote) = sub.find('\"') {
                let raw = &sub[..end_quote];
                let msg = raw.trim_start();
                if !self.output_buffer.is_empty() && !self.output_buffer.ends_with('\n') {
                    self.output_buffer.push(' ');
                }
                self.output_buffer.push_str(msg);
            }
        }
        Ok(())
    }

    /// Procesa la instrucción IF.
    pub fn forth_if(&mut self, tokens: &[String], i: &mut usize) -> Result<(), String> {
        *i += 1;
        if self.stack.is_empty() {
            return Err(String::from("stack-underflow"));
        }
        let cond = self.stack.pop()?;
        let condition = cond != 0;
        self.execute_if(tokens, i, condition)
    }

    /// Ejecuta el bloque de código correspondiente a una estructura IF...THEN.
    pub fn execute_if(
        &mut self,
        tokens: &[String],
        i: &mut usize,
        condition: bool,
    ) -> Result<(), String> {
        let start = *i;
        let mut level = 1;
        let mut else_index = None;
        while *i < tokens.len() {
            let t = tokens[*i].to_uppercase();
            if t == "IF" {
                level += 1;
            } else if t == "THEN" {
                level -= 1;
                if level == 0 {
                    break;
                }
            } else if t == "ELSE" && level == 1 {
                else_index = Some(*i);
            }
            *i += 1;
        }
        if level != 0 {
            return Err(String::from("missing THEN"));
        }
        let then_index = *i;
        if condition {
            let end = else_index.unwrap_or(then_index);
            self.execute_block(&tokens[start..end])?;
        } else if let Some(ei) = else_index {
            self.execute_block(&tokens[ei + 1..then_index])?;
        }
        *i += 1;
        Ok(())
    }

    /// Ejecuta un bloque de tokens.
    pub fn execute_block(&mut self, block: &[String]) -> Result<(), String> {
        let mut j = 0;
        while j < block.len() {
            self.execute_token(block, &mut j)?;
        }
        Ok(())
    }

    /// Realiza una operación binaria sobre la pila.
    pub fn binary_op<F>(&mut self, op: F) -> Result<(), String>
    where
        F: Fn(i16, i16) -> i16,
    {
        if self.stack.len() < 2 {
            return Err(String::from("stack-underflow"));
        }
        let b = self.stack.pop()?;
        let a = self.stack.pop()?;
        self.stack.push(op(a, b))
    }

    /// Realiza una operación binaria (de resultado booleano) sobre la pila.
    pub fn binary_op_bool<F>(&mut self, op: F) -> Result<(), String>
    where
        F: Fn(i16, i16) -> i16,
    {
        self.binary_op(op)
    }

    /// Realiza una operación unaria sobre la pila.
    pub fn unary_op<F>(&mut self, op: F) -> Result<(), String>
    where
        F: Fn(i16) -> i16,
    {
        if self.stack.is_empty() {
            return Err(String::from("stack-underflow"));
        }
        let a = self.stack.pop()?;
        self.stack.push(op(a))
    }

    /// Realiza la división.
    pub fn div_op(&mut self) -> Result<(), String> {
        if self.stack.len() < 2 {
            return Err(String::from("stack-underflow"));
        }
        let b = self.stack.pop()?;
        let a = self.stack.pop()?;
        if b == 0 {
            return Err(String::from("division-by-zero"));
        }
        self.stack.push(a.wrapping_div(b))
    }

    /// Duplica el elemento superior de la pila.
    pub fn dup(&mut self) -> Result<(), String> {
        let top = self.stack.peek()?;
        self.stack.push(top)
    }

    /// Elimina el elemento superior de la pila.
    pub fn drop(&mut self) -> Result<(), String> {
        let _ = self.stack.pop()?;
        Ok(())
    }

    /// Intercambia los dos elementos superiores de la pila.
    pub fn swap(&mut self) -> Result<(), String> {
        if self.stack.len() < 2 {
            return Err(String::from("stack-underflow"));
        }
        let b = self.stack.pop()?;
        let a = self.stack.pop()?;
        self.stack.push(b)?;
        self.stack.push(a)
    }

    /// Copia el segundo elemento en la cima de la pila.
    pub fn over(&mut self) -> Result<(), String> {
        if self.stack.len() < 2 {
            return Err(String::from("stack-underflow"));
        }
        let val = self.stack.top_offset(1)?;
        self.stack.push(val)
    }

    /// Rota los tres elementos superiores de la pila.
    pub fn rot(&mut self) -> Result<(), String> {
        if self.stack.len() < 3 {
            return Err(String::from("stack-underflow"));
        }
        let c = self.stack.pop()?;
        let b = self.stack.pop()?;
        let a = self.stack.pop()?;
        self.stack.push(b)?;
        self.stack.push(c)?;
        self.stack.push(a)
    }

    /// Saca el elemento superior de la pila e imprime su valor.
    pub fn dot(&mut self) -> Result<(), String> {
        let val = self.stack.pop()?;
        if !self.output_buffer.is_empty() && !self.output_buffer.ends_with('\n') {
            self.output_buffer.push(' ');
        }
        self.output_buffer.push_str(&val.to_string());
        Ok(())
    }

    /// Saca el elemento superior de la pila e imprime su carácter.
    pub fn emit_char(&mut self) -> Result<(), String> {
        let val = self.stack.pop()?;
        match char::from_u32(val as u32) {
            Some(ch) => {
                if !self.output_buffer.is_empty() && !self.output_buffer.ends_with('\n') {
                    self.output_buffer.push(' ');
                }
                self.output_buffer.push(ch);
                Ok(())
            }
            None => Err(String::from("Valor fuera de rango para EMIT")),
        }
    }
}
