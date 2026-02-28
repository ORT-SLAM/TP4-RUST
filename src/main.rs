enum Expr {
    Num(f64),
    Add(Box<Expr>, Box<Expr>),
    Mul(Box<Expr>, Box<Expr>)
}

fn eval(expr: &Expr) -> f64 {
    match expr {
        Expr::Num(n) => *n,
        Expr::Add(left, right) => eval(left) + eval(right),
        Expr::Mul(left, right) => eval(left) * eval(right),
    }
}

fn classify_number(n: i32) -> &'static str {
    let num = Some(n);
    match num {
        Some(x) if x > 0 => "Positif",
        Some(x) if x < 0 => "Négatif",
        _ => "Zéro",
    }
}

fn main() {
    let expr = Expr::Mul(
        Box::new(Expr::Add(
            Box::new(Expr::Num(2.0)),
            Box::new(Expr::Num(3.0)),
        )),
        Box::new(Expr::Num(4.0)),
    );
    println!("(2 + 3) * 4 = {}", eval(&expr)); // 20
    println!("{}", classify_number(20));

    // Exercice 3 — Destructuring de tuples
    let students = vec![
        (String::from("Alice"), 95),
        (String::from("Bob"), 82),
        (String::from("Charlie"), 78),
    ];

    for (name, score) in &students {
        println!("{name} a eu {score}");
    }
}
