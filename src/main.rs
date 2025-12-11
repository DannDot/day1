type Instruction = (String, i32);
type State = (i32, i32, String, i32, Vec<Instruction>, usize); // (zero_count, position, direction, steps_left, instructions, instruction_index)

fn read_file() -> String {
    std::fs::read_to_string("input1.txt").expect("Failed to read file")
}

fn parse_instructions(content: &str) -> Vec<Instruction> {
    content
        .lines()
        .map(|line| {
            let (dir, steps) = line.split_at(1);
            (dir.to_string(), steps.parse::<i32>().unwrap())
        })
        .collect()
}

fn move_position(position: i32, instruction: &Instruction) -> i32 {
    let (direction, steps) = instruction;
    match direction.as_str() {
        "R" => (position + *steps) % 100,
        "L" => (position - *steps + 100) % 100,
        _ => position,
    }
}

fn init_state(instructions: Vec<Instruction>) -> State {
    (0, 50, String::new(), 0, instructions, 0)
}

fn step_state(state: &State) -> State {
    let (zero_count, position, direction, steps_left, instructions, instruction_index) = state;

    if *instruction_index < instructions.len() {
        let (next_direction, next_steps) = &instructions[*instruction_index];

        let new_position = move_position(*position, &(next_direction.clone(), *next_steps));

        (
            if new_position == 0 { *zero_count + 1 } else { *zero_count },
            new_position,
            next_direction.clone(),
            *next_steps,
            instructions.clone(),
            *instruction_index + 1,
        )
    } else {
        state.clone() 
    }
}

fn main() {
    let content = read_file();
    let instructions = parse_instructions(&content);
    let mut state = init_state(instructions);

    while state.5 < state.4.len() {
        state = step_state(&state);
    }

    println!("{:?}", state.0);
}
