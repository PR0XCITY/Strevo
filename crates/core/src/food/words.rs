use super::kinds::{FoodItem, Slot};

pub fn num(x: f64) -> String {
    let n = (x * 100.0).round() / 100.0;
    let s = format!("{n}");
    match s.split_once('.') {
        Some((a, b)) => format!("{}.{b}", thousands(a)),
        None => thousands(&s),
    }
}

pub fn whole(x: f64) -> String {
    thousands(&format!("{}", x.round() as i64))
}

fn thousands(s: &str) -> String {
    let mut r = String::new();
    for (k, c) in s.chars().enumerate() {
        if k > 0 && (s.len() - k).is_multiple_of(3) {
            r.push(',');
        }
        r.push(c);
    }
    r
}

pub fn soft(s: &str) -> String {
    let mut c = s.chars();
    let (Some(a), b) = (c.next(), c.next()) else {
        return String::new();
    };
    if b.is_some_and(char::is_uppercase) {
        return s.into();
    }
    let r: String = s.chars().skip(1).collect();
    format!("{}{r}", a.to_lowercase())
}

pub fn capital(s: &str) -> String {
    let mut c = s.chars();
    match c.next() {
        Some(a) => a.to_uppercase().chain(c).collect(),
        None => String::new(),
    }
}

pub fn join_and(l: &[String]) -> String {
    match l {
        [] => String::new(),
        [a] => a.clone(),
        [a @ .., b] => format!("{} and {b}", a.join(", ")),
    }
}

pub fn amount(x: &FoodItem) -> String {
    let n = soft(&x.name);
    if x.qty == 1.0 {
        return n;
    }
    if let Some((a, u)) = x.unit.split_once(' ') {
        if let (Ok(k), "g" | "ml") = (a.parse::<f64>(), u) {
            return format!("{} {u} {n}", num(k * x.qty));
        }
    }
    format!("{} {n}", num(x.qty))
}

pub fn amounts(l: &[FoodItem]) -> String {
    let mut r = Vec::new();
    for x in l {
        r.push(amount(x));
    }
    r.join(", ")
}

pub fn slot_list(l: &[(Slot, Option<String>)]) -> String {
    let mut r = Vec::new();
    for (s, usual) in l {
        r.push(match usual {
            Some(m) => format!("your {}", soft(m)),
            None => s.word().to_string(),
        });
    }
    capital(&join_and(&r))
}
