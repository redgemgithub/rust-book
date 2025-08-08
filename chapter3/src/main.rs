use rand::{seq::SliceRandom, Rng};

fn main() {
    let mut num_of_correct = 0;
    while num_of_correct < 3 {
        println!("type1");
        type1();
        println!("type2");
        type2();
        num_of_correct += 1;
    }
    println!("クリア！")
}

fn type1() {
    let quiz_mode = rand::thread_rng().gen_range(1..=2);
    match quiz_mode {
        1 => loop {
            let op1 = rand::thread_rng().gen_range(0..100);
            let op2 = rand::thread_rng().gen_range(0..100);
            println!("{} + {} = ??", op1, op2);
            println!("?? の値を入力して下さい:");
            let mut ans_input = String::new();
            std::io::stdin().read_line(&mut ans_input).unwrap();
            let ans_input = ans_input.trim().parse::<i32>().unwrap();
            if ans_input == op1 + op2 {
                println!("正解!");
                break;
            } else {
                println!("不正解!");
            }
        },
        2 => loop {
            let op1 = rand::thread_rng().gen_range(0..100);
            let op2 = rand::thread_rng().gen_range(0..100);
            println!("{} - {} = ??", op1, op2);
            println!("?? の値を入力して下さい:");
            let mut ans_input = String::new();
            std::io::stdin().read_line(&mut ans_input).unwrap();
            let ans_input = ans_input.trim().parse::<i32>().unwrap();
            if ans_input == op1 - op2 {
                println!("正解!");
                break;
            } else {
                println!("不正解!");
            }
        },
        _ => unreachable!(),
    }
}

fn type2() {
    #[derive(Debug, Clone, Copy)]
    enum QuizMode {
        Add,
        Sub,
    }
    impl QuizMode {
        fn random_choice() -> Self {
            let choices = [QuizMode::Add, QuizMode::Sub];
            *choices.choose(&mut rand::thread_rng()).unwrap()
        }
    }
    let op1 = rand::thread_rng().gen_range(0..100);
    let op2 = rand::thread_rng().gen_range(0..100);
    let (message, correct_value) = match QuizMode::random_choice() {
        QuizMode::Add => (format!("{} + {} = ??", op1, op2), op1 + op2),
        QuizMode::Sub => (format!("{} - {} = ??", op1, op2), op1 - op2),
    };
    loop {
        println!("{}", message);
        println!("?? の値を入力して下さい:");
        let mut ans_input = String::new();
        if std::io::stdin().read_line(&mut ans_input).is_err() {
            println!("入力エラーが発生しました。もう一度試してください。");
            continue;
        }
        if let Ok(value) = ans_input.trim().parse::<i32>() {
            if value == correct_value {
                println!("正解!");
                break;
            } else {
                println!("不正解!");
            }
        } else {
            println!("無効な入力です。整数を入力してください。");
        }
    }
}
