///-------------------------------------------------------------------------------
///
/// This is your calculator implementation task
/// to practice enums, structs, and methods.
///
/// Complete the implementation of the Calculator struct and its methods.
///
/// The calculator should support basic arithmetic
/// operations (addition, subtraction, multiplication)
/// with overflow protection and maintain a history
/// of operations.
///
/// Tasks:
/// 1. Implement the OperationType enum methods
/// 2. Implement the Operation struct constructor
/// 3. Implement all Calculator methods
///
///-------------------------------------------------------------------------------

#[derive(Clone)]
pub enum OperationType {
    Addition,
    Subtraction,
    Multiplication,
}

impl OperationType {
    // TODO: Return the string representation of the operation sign
    // Addition -> "+", Subtraction -> "-", Multiplication -> "*"
    pub fn get_sign(&self) -> &str {
        match self {
            OperationType::Addition => "+",
            OperationType::Subtraction => "-",
            OperationType::Multiplication => "*",
        }
    }

    // TODO: Perform the operation on two i64 numbers with overflow protection
    // Return Some(result) on success, None on overflow
    //
    // Example: OperationType::Multiplication.perform(x, y)
    pub fn perform(&self, x: i64, y: i64) -> Option<i64> {
        match self {
            OperationType::Addition => x.checked_add(y),
            OperationType::Subtraction => x.checked_sub(y),
            OperationType::Multiplication => x.checked_mul(y),
        }
    }
}

#[derive(Clone)]
pub struct Operation {
    pub first_num: i64,
    pub second_num: i64,
    pub operation_type: OperationType,
}

impl Operation {
    // TODO: Create a new Operation with the given parameters
    pub fn new(first_num: i64, second_num: i64, operation_type: OperationType) -> Self {
        Operation {
            first_num,
            second_num,
            operation_type,
        }
    }
}

pub struct Calculator {
    pub history: Vec<Operation>,
}

impl Calculator {
    // TODO: Create a new Calculator with empty history
    pub fn new() -> Self {
        Calculator {
            history: Vec::new(),
        }
    }

    // TODO: Perform addition and store successful operations in history
    // Return Some(result) on success, None on overflow
    pub fn addition(&mut self, x: i64, y: i64) -> Option<i64> {
        let result = x.checked_add(y);
        if let Some(_result) = result {
            self.history
                .push(Operation::new(x, y, OperationType::Addition));
        }
        result
    }

    // TODO: Perform subtraction and store successful operations in history
    // Return Some(result) on success, None on overflow
    pub fn subtraction(&mut self, x: i64, y: i64) -> Option<i64> {
        let result = x.checked_sub(y);
        if let Some(_result) = result {
            self.history
                .push(Operation::new(x, y, OperationType::Subtraction));
        }
        result
    }

    // TODO: Perform multiplication and store successful operations in history
    // Return Some(result) on success, None on overflow
    pub fn multiplication(&mut self, x: i64, y: i64) -> Option<i64> {
        let result = x.checked_mul(y);
        if let Some(_result) = result {
            self.history
                .push(Operation::new(x, y, OperationType::Multiplication));
        }
        result
    }

    // TODO: Generate a formatted string showing all operations in history
    // Format: "index: first_num operation_sign second_num = result\n"
    //
    // Example: "0: 5 + 3 = 8\n1: 10 - 2 = 8\n"
    pub fn show_history(&self) -> String {
        let mut results = String::new();
        for (idx, ops) in self.history.iter().enumerate() {
            let result = match ops.operation_type {
                OperationType::Addition => ops.first_num + ops.second_num,
                OperationType::Subtraction => ops.first_num - ops.second_num,
                OperationType::Multiplication => ops.first_num * ops.second_num,
            };
            results.push_str(&format!(
                "{}: {} {} {} = {}\n",
                idx,
                ops.first_num,
                ops.operation_type.get_sign(),
                ops.second_num,
                result
            ));
        }
        results
    }

    // TODO: Repeat an operation from history by index
    // Add the repeated operation to history and return the result
    // Return None if the index is invalid
    pub fn repeat(&mut self, operation_index: usize) -> Option<i64> {
        if let Some(ops) = self.history.get(operation_index) {
            let result = match ops.operation_type {
                OperationType::Addition => ops.first_num + ops.second_num,
                OperationType::Subtraction => ops.first_num - ops.second_num,
                OperationType::Multiplication => ops.first_num * ops.second_num,
            };
            self.history.push(Operation {
                first_num: ops.first_num,
                operation_type: ops.operation_type.clone(),
                second_num: ops.second_num,
            });
            Some(result)
        } else {
            None
        }
    }

    // TODO: Clear all operations from history
    pub fn clear_history(&mut self) {
        self.history.clear();
    }
}
