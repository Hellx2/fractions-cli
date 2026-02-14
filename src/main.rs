use std::{
    fmt::Display,
    io::{stdin, stdout, Write},
    mem::swap,
};

use num::Integer;

#[derive(Copy, Debug, Clone)]
pub struct Fraction(i64, i64);

impl Display for Fraction {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.1 == 1 {
            write!(f, "{}", self.0)
        } else {
            write!(f, "{}/{}", self.0, self.1)
        }
    }
}

impl Into<(i64, i64)> for Fraction {
    fn into(self) -> (i64, i64) {
        (self.0, self.1)
    }
}

impl From<(i64, i64)> for Fraction {
    fn from(value: (i64, i64)) -> Self {
        Fraction {
            0: value.0,
            1: value.1,
        }
    }
}

fn main() {
    let mut line = String::new();

    loop {
        line.clear();

        print!(" >>> ");
        stdout().flush().unwrap();

        match stdin().read_line(&mut line) {
            Ok(_) => (),
            Err(_) => continue,
        }

        let parts: Vec<&str> = line.split_whitespace().collect();

        match parts[0] {
            "add" | "sub" => {
                let items: Vec<(&str, &str)> = parts
                    .iter()
                    .skip(1)
                    .map(|x| x.split_once("/").unwrap_or((x, "1")))
                    .collect();
                let mut x = add(
                    (items[0].0.parse().unwrap(), items[0].1.parse().unwrap()).into(),
                    (
                        if parts[0] == "sub" {
                            -items[1].0.parse::<i64>().unwrap()
                        } else {
                            items[1].0.parse().unwrap()
                        },
                        items[1].1.parse().unwrap(),
                    )
                        .into(),
                );

                for i in items.iter().skip(2).collect::<Vec<&(&str, &str)>>() {
                    x = add(
                        x,
                        (
                            if parts[0] == "sub" {
                                -i.0.parse::<i64>().unwrap()
                            } else {
                                i.0.parse().unwrap()
                            },
                            i.1.parse().unwrap(),
                        )
                            .into(),
                    )
                }
                println!("{x}")
            }
            "mul" | "div" => {
                let mut items: Vec<(&str, &str)> = parts
                    .iter()
                    .skip(1)
                    .map(|x| x.split_once("/").unwrap_or((x, "1")))
                    .collect();

                if parts[0] == "div" {
                    let a = &mut items[1];
                    swap(&mut a.0, &mut a.1)
                }

                let mut x = mul(
                    (items[0].0.parse().unwrap(), items[0].1.parse().unwrap()).into(),
                    (items[1].0.parse().unwrap(), items[1].1.parse().unwrap()).into(),
                );

                for i in items.iter_mut().skip(2).collect::<Vec<&mut (&str, &str)>>() {
                    if parts[0] == "div" {
                        swap(&mut i.0, &mut i.1)
                    }
                    x = mul(x, (i.0.parse().unwrap(), i.1.parse().unwrap()).into())
                }

                println!("{x}");
            }
            "exit" | "quit" => {
                std::process::exit(0);
            }
            "help" => {
                println!("Usage:");
                println!("add <fraction1> <fraction2> [<fraction3> [...]]");
                println!("sub <fraction1> <fraction2> [<fraction3> [...]]");
                println!("mul <fraction1> <fraction2> [<fraction3> [...]]");
                println!("div <fraction1> <fraction2> [<fraction3> [...]]");
                println!("exit");
                println!("quit");
            }
            a => {
                println!("Unrecognized command '{a}'!");
                println!("Type 'help' for a list of commands.");
            }
        }
    }
}

pub fn simplify(fraction: Fraction) -> Fraction {
    let divisor = (fraction.0).gcd(&(fraction.1));
    (fraction.0 / divisor, fraction.1 / divisor).into()
}

pub fn add(fraction1: Fraction, fraction2: Fraction) -> Fraction {
    let fract1 = simplify(fraction1);
    let fract2 = simplify(fraction2);

    simplify(
        (
            fract1.0 * fract2.1 + fract2.0 * fract1.1,
            fract1.1 * fract2.1,
        )
            .into(),
    )
}

pub fn mul(fraction1: Fraction, fraction2: Fraction) -> Fraction {
    let fract1 = simplify(fraction1);
    let fract2 = simplify(fraction2);

    simplify((fract1.0 * fract2.0, fract1.1 * fract2.1).into())
}

