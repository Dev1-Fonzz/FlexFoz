// Tiada akses fail, rangkaian atau proses. Semua sumber dihadkan.
use crate::compiler::{Op, Program, Value};
use crate::lexer::fail;
use std::rc::Rc;

fn pop(st: &mut Vec<Value>) -> Result<Value, String> {
    st.pop().ok_or_else(|| "empty stack".to_string())
}

const MEM_LIMIT: usize = 64 * 1024 * 1024;

fn weight(v: &Value) -> usize {
    match v {
        Value::Str(s) => 32 + s.len(),
        Value::Rec(r) | Value::List(r) => 32 + r.iter().map(weight).sum::<usize>(),
        _ => 32,
    }
}

fn show(v: Value) -> String {
    match v {
        Value::Num(x) => format!("{:.14e}", x).parse::<f64>().unwrap_or(x).to_string(),
        Value::Str(s) => s,
        Value::Bool(b) => b.to_string(),
        Value::Rec(v) => format!("({})", v.iter().cloned().map(show).collect::<Vec<_>>().join(", ")),
        Value::List(v) => format!("[{}]", v.iter().cloned().map(show).collect::<Vec<_>>().join(", ")),
    }
}

pub fn run(g: &Program, out: &mut dyn std::io::Write, max_steps: u64) -> Result<(), String> {
    let mut st: Vec<Value> = Vec::new();
    let mut frames = vec![(0usize, vec![Value::Num(0.0); g.slots])];
    let (mut pc, mut live, mut printed, mut steps, mut created) = (0usize, g.slots, 0usize, 0u64, 0usize);
    let mut held = 0usize;
    loop {
        let ins = g.code[pc];
        pc += 1;
        let err = |m: &str| fail(ins.line, &format!("runtime error: {m}"));
        steps += 1;
        if steps > max_steps { return Err(err("step limit reached")); }
        if st.len() > 1024 { return Err(err("stack limit reached")); }
        let top = frames.len() - 1;
        match ins.op {
            Op::Const => st.push(g.consts[ins.arg].clone()),
            Op::Load => st.push(frames[top].1[ins.arg].clone()),
            Op::Store => frames[top].1[ins.arg] = pop(&mut st)?,
            Op::Neg => match pop(&mut st)? {
                Value::Num(x) => st.push(Value::Num(-x)),
                _ => return Err(err("invalid type")),
            },
            Op::Jump => pc = ins.arg,
            Op::JumpFalse => if pop(&mut st)? == Value::Bool(false) { pc = ins.arg },
            Op::Print | Op::Write => {
                let mut s = show(pop(&mut st)?);
                if ins.op == Op::Print { s.push('\n'); }
                printed += s.len();
                if printed > 1_000_000 { return Err(err("output limit reached")); }
                write!(out, "{s}").map_err(|_| err("failed to write output"))?;
            }
            Op::Esc => {
                let s = show(pop(&mut st)?)
                    .replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
                    .replace('"', "&quot;").replace('\'', "&#39;");
                st.push(Value::Str(s));
            }
            Op::Pop => { pop(&mut st)?; }
            Op::MakeRec => {
                let at = st.len().checked_sub(ins.arg).ok_or_else(|| err("empty stack"))?;
                let items = st.split_off(at);
                st.push(Value::Rec(Rc::new(items)));
            }
            Op::GetField => match pop(&mut st)? {
                Value::Rec(r) => st.push(r[ins.arg].clone()),
                _ => return Err(err("invalid type")),
            },
            Op::SetField => {
                let v = pop(&mut st)?;
                let Value::Rec(rc) = &mut frames[top].1[ins.arg / 32] else { return Err(err("invalid type")) };
                Rc::make_mut(rc)[ins.arg % 32] = v;
            }
            Op::SetIndexField => {
                let v = pop(&mut st)?;
                held += weight(&v);
                if held > MEM_LIMIT { return Err(err("memory limit reached")); }
                let i = pop(&mut st)?;
                let Value::List(rc) = &mut frames[top].1[ins.arg / 32] else { return Err(err("invalid type")) };
                if Rc::strong_count(rc) > 1 { created += rc.len(); }
                if created > 4_000_000 { return Err(err("list memory limit reached")); }
                let items = Rc::make_mut(rc);
                let at = match i {
                    Value::Num(x) if x >= 0.0 && x.fract() == 0.0 && (x as usize) < items.len() => x as usize,
                    _ => return Err(err("index out of range")),
                };
                match &mut items[at] {
                    Value::Rec(r) => Rc::make_mut(r)[ins.arg % 32] = v,
                    _ => return Err(err("invalid type")),
                }
            }
            Op::Abs | Op::Round | Op::Ceil | Op::Upper | Op::Lower | Op::Trim | Op::Sum => {
                let v = pop(&mut st)?;
                st.push(match (ins.op, v) {
                    (Op::Abs, Value::Num(x)) => Value::Num(x.abs()),
                    (Op::Round, Value::Num(x)) => Value::Num(x.round()),
                    (Op::Ceil, Value::Num(x)) => Value::Num(x.ceil()),
                    (Op::Upper, Value::Str(s)) => Value::Str(s.to_uppercase()),
                    (Op::Lower, Value::Str(s)) => Value::Str(s.to_lowercase()),
                    (Op::Trim, Value::Str(s)) => Value::Str(s.trim().to_string()),
                    (Op::Sum, Value::List(l)) => {
                        let mut t = 0.0;
                        for x in l.iter() { if let Value::Num(n) = x { t += n; } }
                        if !t.is_finite() { return Err(err("number out of range")); }
                        Value::Num(t)
                    }
                    _ => return Err(err("invalid type")),
                });
                if let Some(Value::Str(s)) = st.last() { if s.len() > 65536 { return Err(err("string is too long")); } }
            }
            Op::Contains | Op::Max | Op::Min | Op::Join | Op::Split | Op::Range => {
                let b = pop(&mut st)?;
                let a = pop(&mut st)?;
                st.push(match (ins.op, a, b) {
                    (Op::Contains, Value::Str(x), Value::Str(y)) => Value::Bool(x.contains(y.as_str())),
                    (Op::Max, Value::Num(x), Value::Num(y)) => Value::Num(x.max(y)),
                    (Op::Min, Value::Num(x), Value::Num(y)) => Value::Num(x.min(y)),
                    (Op::Join, Value::List(l), Value::Str(sep)) => {
                        let parts: Vec<String> = l.iter().map(|v| show(v.clone())).collect();
                        let s = parts.join(sep.as_str());
                        if s.len() > 65536 { return Err(err("string is too long")); }
                        Value::Str(s)
                    }
                    (Op::Split, Value::Str(s), Value::Str(sep)) => {
                        if sep.is_empty() { return Err(err("separator must not be empty")); }
                        let items: Vec<Value> = s.split(sep.as_str()).map(|p| Value::Str(p.to_string())).collect();
                        created += items.len();
                        held += items.iter().map(weight).sum::<usize>();
                        if held > MEM_LIMIT { return Err(err("memory limit reached")); }
                        if created > 4_000_000 { return Err(err("list memory limit reached")); }
                        Value::List(Rc::new(items))
                    }
                    (Op::Range, Value::Num(x), Value::Num(y)) => {
                        let (lo, hi) = (x.ceil(), y.floor());
                        let span = hi - lo;
                        if span > 100_000.0 { return Err(err("list is too long")); }
                        let n = if span >= 0.0 { span as usize + 1 } else { 0 };
                        created += n;
                        held += n * 32;
                        if held > MEM_LIMIT { return Err(err("memory limit reached")); }
                        if created > 4_000_000 { return Err(err("list memory limit reached")); }
                        Value::List(Rc::new((0..n).map(|k| Value::Num(lo + k as f64)).collect()))
                    }
                    _ => return Err(err("invalid type")),
                });
            }
            Op::NewList => st.push(Value::List(Rc::new(Vec::new()))),
            Op::MakeList => {
                created += ins.arg;
                if created > 4_000_000 { return Err(err("list memory limit reached")); }
                let at = st.len().checked_sub(ins.arg).ok_or_else(|| err("empty stack"))?;
                let items = st.split_off(at);
                held += items.iter().map(weight).sum::<usize>();
                if held > MEM_LIMIT { return Err(err("memory limit reached")); }
                st.push(Value::List(Rc::new(items)));
            }
            Op::Index => {
                let i = pop(&mut st)?;
                let l = pop(&mut st)?;
                match (l, i) {
                    (Value::List(v), Value::Num(x)) if x >= 0.0 && x.fract() == 0.0 && (x as usize) < v.len() => st.push(v[x as usize].clone()),
                    (Value::List(_), Value::Num(_)) => return Err(err("index out of range")),
                    _ => return Err(err("invalid type")),
                }
            }
            Op::SetIndex | Op::Push => {
                let v = pop(&mut st)?;
                held += weight(&v);
                if held > MEM_LIMIT { return Err(err("memory limit reached")); }
                let idx = if ins.op == Op::SetIndex { Some(pop(&mut st)?) } else { None };
                let Value::List(rc) = &mut frames[top].1[ins.arg] else { return Err(err("invalid type")) };
                if Rc::strong_count(rc) > 1 { created += rc.len(); }
                if created > 4_000_000 { return Err(err("list memory limit reached")); }
                let items = Rc::make_mut(rc);
                match idx {
                    Some(Value::Num(x)) if x >= 0.0 && x.fract() == 0.0 && (x as usize) < items.len() => items[x as usize] = v,
                    Some(_) => return Err(err("index out of range")),
                    None => {
                        if items.len() >= 100_000 { return Err(err("list is too long")); }
                        created += 1;
                        items.push(v);
                    }
                }
            }
            Op::JumpFalseKeep | Op::JumpTrueKeep => {
                if st.last() == Some(&Value::Bool(ins.op == Op::JumpTrueKeep)) { pc = ins.arg; } else { pop(&mut st)?; }
            }
            Op::Not => match pop(&mut st)? {
                Value::Bool(b) => st.push(Value::Bool(!b)),
                _ => return Err(err("invalid type")),
            },
            Op::ToText => { let v = pop(&mut st)?; st.push(Value::Str(show(v))); }
            Op::ToNum | Op::Len | Op::Sqrt | Op::Floor => {
                let v = pop(&mut st)?;
                st.push(match (ins.op, v) {
                    (Op::ToNum, Value::Str(s)) => match s.trim().parse::<f64>() {
                        Ok(x) if x.is_finite() => Value::Num(x),
                        _ => return Err(err("invalid number")),
                    },
                    (Op::Len, Value::Str(s)) => Value::Num(s.chars().count() as f64),
                    (Op::Len, Value::List(l)) => Value::Num(l.len() as f64),
                    (Op::Sqrt, Value::Num(x)) if x >= 0.0 => Value::Num(x.sqrt()),
                    (Op::Sqrt, Value::Num(_)) => return Err(err("square root of a negative number")),
                    (Op::Floor, Value::Num(x)) => Value::Num(x.floor()),
                    _ => return Err(err("invalid type")),
                });
            }
            Op::Call => {
                let f = &g.funcs[ins.arg];
                if frames.len() > 200 || live + f.slots > 2048 { return Err(err("recursion limit reached")); }
                let mut slots = vec![Value::Num(0.0); f.slots];
                for k in (0..f.params.len()).rev() { slots[k] = pop(&mut st)?; }
                live += f.slots;
                frames.push((pc, slots));
                pc = f.entry;
            }
            Op::Ret => {
                let (back, slots) = frames.pop().ok_or_else(|| err("missing frame"))?;
                live -= slots.len();
                pc = back;
            }
            Op::Halt => return Ok(()),
            op => {
                let b = pop(&mut st)?;
                let a = pop(&mut st)?;
                if op == Op::Eq || op == Op::Ne {
                    st.push(Value::Bool((a == b) == (op == Op::Eq)));
                    continue;
                }
                let v = match (a, b) {
                    (Value::Str(x), Value::Str(y)) => {
                        if x.len() + y.len() > 65536 { return Err(err("string is too long")); }
                        Value::Str(x + &y)
                    }
                    (Value::Num(x), Value::Num(y)) => {
                        if (op == Op::Div || op == Op::Mod) && y == 0.0 { return Err(err("division by zero")); }
                        match op {
                            Op::Lt => Value::Bool(x < y),
                            Op::Le => Value::Bool(x <= y),
                            Op::Gt => Value::Bool(x > y),
                            Op::Ge => Value::Bool(x >= y),
                            _ => {
                                let r = match op {
                                    Op::Add => x + y,
                                    Op::Sub => x - y,
                                    Op::Mul => x * y,
                                    Op::Div => x / y,
                                    _ => x % y,
                                };
                                if !r.is_finite() { return Err(err("number out of range")); }
                                Value::Num(r)
                            }
                        }
                    }
                    _ => return Err(err("invalid type")),
                };
                st.push(v);
            }
        }
    }
}
