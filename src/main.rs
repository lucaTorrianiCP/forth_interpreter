use std::collections::HashMap;
use std::io;

enum FunctionMode {
    Init,
    Body(String),
}

enum Mode {
    Normal,
    Function(FunctionMode),
}

fn main() -> io::Result<()> {
    let mut stack: Vec<String> = vec![];
    let mut mode = Mode::Normal;
    let mut functions: HashMap<String, Vec<String>> = HashMap::new();

    loop {
        let mut buffer = String::new();
        io::stdin().read_line(&mut buffer)?;

        buffer.pop();

        // modalita'
        let tokens: Vec<String> = buffer.split(' ').map(|s| s.to_string()).collect();

        parse(&mut functions, &mut mode, &mut stack, tokens.clone());

        println!("stack {:?}", stack);
    }

    Ok(())
}

fn binary_operation(stack: &mut Vec<String>, function: fn(i32, i32) -> i32) {
    let value1 = stack.pop().unwrap().parse::<i32>().unwrap();
    let value2 = stack.pop().unwrap().parse::<i32>().unwrap();

    let result = function(value1, value2);

    stack.push(format!("{}", result));
}

fn parse(
    functions: &mut HashMap<String, Vec<String>>,
    mode: &mut Mode,
    stack: &mut Vec<String>,
    tokens: Vec<String>,
) {
    for token in tokens {
        match mode {
            Mode::Normal => match token.as_str() {
                ":" => {
                    *mode = Mode::Function(FunctionMode::Init);
                }
                "+" => {
                    binary_operation(stack, |v1, v2| v2 + v1);
                }
                "-" => {
                    binary_operation(stack, |v1, v2| v2 - v1);
                }
                "*" => {
                    binary_operation(stack, |v1, v2| v2 * v1);
                }
                "/" => {
                    binary_operation(stack, |v1, v2| v2 / v1);
                }
                "mod" => {
                    binary_operation(stack, |v1, v2| v2 % v1);
                }
                _ => {
                    let function = functions.get(token.as_str());
                    match function {
                        Some(body) => {
                            parse(functions, mode, stack, body.to_owned());
                        }
                        None => match token.parse::<i32>() {
                            Ok(value) => stack.push(value.to_string()),
                            Err(_) => {}
                        },
                    }
                }
            },
            Mode::Function(FunctionMode::Body(function_name)) => match token.as_str() {
                ";" => {
                    *mode = Mode::Normal;
                }
                _ => {
                    functions
                        .get_mut(function_name)
                        .unwrap()
                        .push(token.to_string());
                    println!("body {:?}", functions.get(function_name));
                }
            },
            Mode::Function(FunctionMode::Init) => {
                functions.insert(token.to_string(), vec![]);
                *mode = Mode::Function(FunctionMode::Body(token.to_string()));
            }
        }
    }
}
