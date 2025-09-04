//! Módulo de la pila Forth.

/// Representa la pila de 16 bits con capacidad limitada.
pub struct ForthStack {
    data: Vec<i16>,
    capacity: usize,
}

impl ForthStack {
    /// Crea una nueva pila con capacidad en bytes (cada i16 = 2 bytes).
    pub fn new(stack_size_bytes: usize) -> Self {
        let capacity = stack_size_bytes / 2;
        ForthStack {
            data: Vec::with_capacity(capacity),
            capacity,
        }
    }

    /// Inserta un valor en la pila o retorna "stack-overflow" si está llena.
    pub fn push(&mut self, value: i16) -> Result<(), String> {
        if self.data.len() >= self.capacity {
            return Err(String::from("stack-overflow"));
        }
        self.data.push(value);
        Ok(())
    }

    /// Extrae el último valor de la pila o retorna "stack-underflow" si está vacía.
    pub fn pop(&mut self) -> Result<i16, String> {
        self.data
            .pop()
            .ok_or_else(|| String::from("stack-underflow"))
    }

    /// Devuelve el último valor sin extraerlo o "stack-underflow".
    pub fn peek(&self) -> Result<i16, String> {
        self.data
            .last()
            .copied()
            .ok_or_else(|| String::from("stack-underflow"))
    }

    /// Retorna el número de elementos en la pila.
    pub fn len(&self) -> usize {
        self.data.len()
    }

    /// Retorna true si la pila está vacía.
    pub fn is_empty(&self) -> bool {
        self.data.is_empty()
    }

    /// Accede a un elemento desde la cima (0 = cima).
    pub fn top_offset(&self, offset: usize) -> Result<i16, String> {
        if offset >= self.len() {
            return Err(String::from("stack-underflow"));
        }
        Ok(self.data[self.len() - 1 - offset])
    }

    /// Devuelve una referencia a todos los elementos de la pila.
    pub fn elements(&self) -> &[i16] {
        &self.data
    }

    /// Limpia la pila.
    pub fn clear(&mut self) {
        self.data.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_is_empty() {
        let stack = ForthStack::new(128);
        assert!(stack.is_empty());
        let mut stack = ForthStack::new(128);
        stack.push(1).unwrap();
        assert!(!stack.is_empty());
    }

    #[test]
    fn test_new_stack() {
        let stack = ForthStack::new(128); // 128 bytes → capacidad = 64 elementos
        assert_eq!(stack.len(), 0);
        assert!(stack.elements().is_empty());
    }

    #[test]
    fn test_push_pop() {
        let mut stack = ForthStack::new(10);
        for i in 1..=5 {
            assert!(stack.push(i).is_ok());
        }
        assert_eq!(stack.len(), 5);
        assert_eq!(stack.push(6), Err(String::from("stack-overflow")));
        for i in (1..=5).rev() {
            assert_eq!(stack.pop(), Ok(i));
        }
        assert_eq!(stack.pop(), Err(String::from("stack-underflow")));
    }

    #[test]
    fn test_peek() {
        let mut stack = ForthStack::new(10);
        assert_eq!(stack.push(42), Ok(()));
        assert_eq!(stack.peek(), Ok(42));
        assert_eq!(stack.len(), 1);
        let empty_stack = ForthStack::new(10);
        assert_eq!(empty_stack.peek(), Err(String::from("stack-underflow")));
    }

    #[test]
    fn test_top_offset() {
        let mut stack = ForthStack::new(10);
        for i in 1..=3 {
            stack.push(i).unwrap();
        }
        assert_eq!(stack.top_offset(0), Ok(3));
        assert_eq!(stack.top_offset(1), Ok(2));
        assert_eq!(stack.top_offset(2), Ok(1));
        assert_eq!(stack.top_offset(3), Err(String::from("stack-underflow")));
    }

    #[test]
    fn test_clear() {
        let mut stack = ForthStack::new(10);
        for i in 0..3 {
            stack.push(i).unwrap();
        }
        assert_eq!(stack.len(), 3);
        stack.clear();
        assert_eq!(stack.len(), 0);
        assert!(stack.elements().is_empty());
    }
}
