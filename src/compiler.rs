use crate::lexer::{fail, lex, suggest, Tok};
use std::collections::HashMap;
use std::rc::Rc;

type Res<T> = Result<T, String>;
#[derive(Clone, Copy, PartialEq)]
pub enum Type { Num, Str, Bool, Void, ListNum, ListStr, ListBool, Rec(usize), ListRec(usize) }

impl Type {
    fn elem(self) -> Option<Type> {
        match self { Type::ListNum => Some(Type::Num), Type::ListStr => Some(Type::Str), Type::ListBool => Some(Type::Bool), Type::ListRec(r) => Some(Type::Rec(r)), _ => None }
    }
    fn list_of(t: Type) -> Option<Type> {
        match t { Type::Num => Some(Type::ListNum), Type::Str => Some(Type::ListStr), Type::Bool => Some(Type::ListBool), Type::Rec(r) => Some(Type::ListRec(r)), _ => None }
    }
}
#[derive(Clone, PartialEq)]
pub enum Value { Num(f64), Str(String), Bool(bool), List(Rc<Vec<Value>>), Rec(Rc<Vec<Value>>) }
#[derive(Clone, Copy, PartialEq)]
pub enum Op { Const, Load, Store, Add, Sub, Mul, Div, Mod, Neg, Eq, Ne, Lt, Le, Gt, Ge, Print, Jump, JumpFalse, Call, Ret, Halt, Write, Esc, Pop,
    Not, JumpFalseKeep, JumpTrueKeep, ToText, ToNum, Len, Sqrt, Floor,
    NewList, MakeList, Index, SetIndex, Push,
    Abs, Round, Ceil, Upper, Lower, Trim, Sum, Contains, Max, Min, Join, Split, Range,
    MakeRec, GetField, SetField, SetIndexField }
#[derive(Clone, Copy)]
pub struct Ins { pub op: Op, pub arg: usize, pub line: usize }
pub struct Func { pub params: Vec<Type>, pub ret: Type, pub entry: usize, pub slots: usize }
pub struct Program { pub code: Vec<Ins>, pub consts: Vec<Value>, pub funcs: Vec<Func>, pub slots: usize }

const RESERVED: &[&str] = &["if", "else", "while", "fn", "return", "true", "false", "print", "number", "text", "bool",
    "for", "in", "and", "or", "not", "record", "list", "push", "import", "const", "break", "continue", "write", "to_text", "to_number", "len", "sqrt", "floor"];

pub const TAGS: &[&str] = &["html", "head", "body", "title", "meta", "style", "script", "header", "footer", "main", "section",
    "nav", "aside", "div", "span", "h1", "h2", "h3", "p", "a", "b", "ul", "ol", "li", "table", "thead", "tbody", "tr", "th",
    "td", "button", "label", "input", "br", "hr", "form", "select", "option", "img", "pre", "code", "strong", "link"];
const EMPTY_TAGS: &[&str] = &["meta", "br", "hr", "input", "img", "link"];

fn foreign(word: &str) -> &'static str {
    match word {
        "elif" | "elsif" | "elseif" => " (FlexFoz writes 'else if')",
        "def" | "func" | "function" => " (FlexFoz declares functions with 'fn')",
        "let" | "var" => " (FlexFoz has no declaration keyword: write name = value)",
        "True" => " (write true)",
        "False" => " (write false)",
        "None" | "null" | "nil" => " (FlexFoz has no null: use \"\" or 0)",
        "println" | "echo" | "printf" | "puts" | "console" => " (use print(...))",
        "str" | "string" => " (use to_text(x))",
        "int" | "float" | "parseInt" | "parseFloat" => " (use to_number(text))",
        "length" => " (use len(x))",
        "append" => " (use push(list, value))",
        "class" | "struct" => " (use record)",
        "switch" | "match" | "case" => " (use if / else if)",
        "foreach" => " (use: for item in list)",
        "then" | "end" | "do" => " (FlexFoz uses indentation; there is no then, do or end)",
        "this" | "self" => " (FlexFoz has no objects; use record fields such as p.name)",
        "try" | "catch" | "except" | "throw" => " (error handling is not available)",
        _ => "",
    }
}

fn builtin(n: &str) -> Option<(Op, Option<Type>, Type)> {
    Some(match n {
        "to_text" => (Op::ToText, None, Type::Str),
        "to_number" => (Op::ToNum, Some(Type::Str), Type::Num),
        "len" => (Op::Len, None, Type::Num),
        "sqrt" => (Op::Sqrt, Some(Type::Num), Type::Num),
        "floor" => (Op::Floor, Some(Type::Num), Type::Num),
        "abs" => (Op::Abs, Some(Type::Num), Type::Num),
        "round" => (Op::Round, Some(Type::Num), Type::Num),
        "ceil" => (Op::Ceil, Some(Type::Num), Type::Num),
        "upper" => (Op::Upper, Some(Type::Str), Type::Str),
        "lower" => (Op::Lower, Some(Type::Str), Type::Str),
        "trim" => (Op::Trim, Some(Type::Str), Type::Str),
        "sum" => (Op::Sum, Some(Type::ListNum), Type::Num),
        _ => return None,
    })
}

fn builtin2(n: &str) -> Option<(Op, Type, Type, Type)> {
    Some(match n {
        "contains" => (Op::Contains, Type::Str, Type::Str, Type::Bool),
        "max" => (Op::Max, Type::Num, Type::Num, Type::Num),
        "min" => (Op::Min, Type::Num, Type::Num, Type::Num),
        "join" => (Op::Join, Type::ListStr, Type::Str, Type::Str),
        "split" => (Op::Split, Type::Str, Type::Str, Type::ListStr),
        "range" => (Op::Range, Type::Num, Type::Num, Type::ListNum),
        _ => return None,
    })
}

struct RecordDef { fields: Vec<(String, Type)> }

enum Cur { Field(usize, usize), IndexField(usize, usize, usize) }

struct LoopCtx { breaks: Vec<usize>, conts: Vec<usize>, cont_to: Option<usize> }

struct Compiler {
    t: Vec<Tok>,
    p: usize,
    out: Program,
    vars: HashMap<String, (usize, Type)>,
    names: HashMap<String, usize>,
    slots: usize,
    depth: usize,
    current: Option<usize>,
    loops: Vec<LoopCtx>,
    globals: HashMap<String, (Value, Type)>,
    interp: bool,
    records: Vec<RecordDef>,
    rec_names: HashMap<String, usize>,
}

impl Compiler {
    fn err(&self, m: &str) -> String { fail(self.t[self.p].line, m) }
    fn is(&self, s: &str) -> bool { self.t[self.p].kind != 's' && self.t[self.p].text == s }
    fn end_of_file(&self) -> bool { self.t[self.p].kind == 'e' }
    fn eat(&mut self, s: &str) -> bool {
        let found = self.is(s);
        if found { self.p += 1; }
        found
    }
    fn need(&mut self, s: &str) -> Res<()> {
        if self.eat(s) { Ok(()) } else { Err(self.err(&format!("expected '{s}'"))) }
    }
    fn emit(&mut self, op: Op, arg: usize) -> Res<usize> {
        if self.out.code.len() >= 100_000 { return Err(self.err("program is too large")); }
        let line = self.t[self.p].line;
        self.out.code.push(Ins { op, arg, line });
        Ok(self.out.code.len() - 1)
    }
    fn constant(&mut self, v: Value) -> Res<()> {
        self.out.consts.push(v);
        self.emit(Op::Const, self.out.consts.len() - 1)?;
        Ok(())
    }
    fn patch(&mut self, at: usize) { self.out.code[at].arg = self.out.code.len(); }
    fn expect(&self, got: Type, want: Type) -> Res<()> {
        if got == want { Ok(()) } else { Err(self.err("type mismatch")) }
    }
    fn enter(&mut self) -> Res<()> {
        if self.depth >= 100 { return Err(self.err("nesting is too deep")); }
        self.depth += 1;
        Ok(())
    }
    fn name(&mut self) -> Res<String> {
        if self.t[self.p].kind != 'i' { return Err(self.err("expected a name")); }
        let n = self.t[self.p].text.clone();
        if RESERVED.contains(&n.as_str()) { return Err(self.err(&format!("reserved word: {n}"))); }
        self.p += 1;
        Ok(n)
    }
    fn type_name(&mut self) -> Res<Type> {
        if self.eat("list") {
            let e = self.type_name()?;
            return Type::list_of(e).ok_or_else(|| self.err("lists hold number, text or bool"));
        }
        if self.eat("number") { Ok(Type::Num) }
        else if self.eat("text") { Ok(Type::Str) }
        else if self.eat("bool") { Ok(Type::Bool) }
        else if self.t[self.p].kind == 'i' && self.rec_names.contains_key(&self.t[self.p].text) {
            let id = self.rec_names[&self.t[self.p].text];
            self.p += 1;
            Ok(Type::Rec(id))
        }
        else { Err(self.err("type must be number, text, bool or a record name")) }
    }
    fn primary(&mut self) -> Res<Type> {
        self.enter()?;
        let x = self.atom()?;
        self.depth -= 1;
        Ok(x)
    }
    fn atom(&mut self) -> Res<Type> {
        let kind = self.t[self.p].kind;
        if kind == 'n' || kind == 's' {
            let text = self.t[self.p].text.clone();
            self.p += 1;
            if kind == 's' {
                if self.interp && text.contains('{') { return self.interpolate(&text); }
                self.constant(Value::Str(text))?;
                return Ok(Type::Str);
            }
            let x = text.parse().map_err(|_| self.err("invalid number"))?;
            self.constant(Value::Num(x))?;
            return Ok(Type::Num);
        }
        if self.eat("true") { self.constant(Value::Bool(true))?; return Ok(Type::Bool); }
        if self.eat("false") { self.constant(Value::Bool(false))?; return Ok(Type::Bool); }
        if self.eat("(") {
            let x = self.expr()?;
            self.need(")")?;
            return Ok(x);
        }
        if self.eat("-") {
            let x = self.primary()?;
            self.expect(x, Type::Num)?;
            self.emit(Op::Neg, 0)?;
            return Ok(Type::Num);
        }
        if self.eat("list") {
            let e = self.type_name()?;
            let t = Type::list_of(e).ok_or_else(|| self.err("lists hold number, text or bool"))?;
            self.emit(Op::NewList, 0)?;
            return Ok(t);
        }
        if self.t[self.p].kind == 'i' && self.t[self.p + 1].text == "(" {
            if let Some(&id) = self.rec_names.get(&self.t[self.p].text) {
                self.p += 2;
                let fields: Vec<Type> = self.records[id].fields.iter().map(|f| f.1).collect();
                for (k, want) in fields.iter().enumerate() {
                    if k > 0 { self.need(",")?; }
                    let got = self.expr()?;
                    self.expect(got, *want)?;
                }
                self.need(")")?;
                self.emit(Op::MakeRec, fields.len())?;
                return self.postfix(Type::Rec(id));
            }
        }
        if self.eat("[") {
            let (mut count, mut elem): (usize, Option<Type>) = (0, None);
            while !self.eat("]") {
                if count > 0 { self.need(",")?; }
                let x = self.expr()?;
                match elem { Some(e) => self.expect(x, e)?, None => elem = Some(x) }
                count += 1;
                if count > 500 { return Err(self.err("list literal is too long (at most 500 items; use push in a loop)")); }
            }
            let Some(e) = elem else { return Err(self.err("an empty list needs a type, for example: list number")) };
            let t = Type::list_of(e).ok_or_else(|| self.err("lists hold number, text or bool"))?;
            self.emit(Op::MakeList, count)?;
            return Ok(t);
        }
        if self.t[self.p].kind == 'i' && self.t[self.p + 1].text == "(" {
            if let Some((op, arg, ret)) = builtin(&self.t[self.p].text).filter(|_| !self.names.contains_key(&self.t[self.p].text)) {
                self.p += 2;
                let got = self.expr()?;
                if let Some(want) = arg { self.expect(got, want)?; }
                if op == Op::Len && got != Type::Str && got.elem().is_none() { return Err(self.err("type mismatch")); }
                self.need(")")?;
                self.emit(op, 0)?;
                return Ok(ret);
            }
        }
        if self.t[self.p].kind == 'i' && self.t[self.p + 1].text == "(" {
            if let Some((op, a1, a2, ret)) = builtin2(&self.t[self.p].text).filter(|_| !self.names.contains_key(&self.t[self.p].text)) {
                self.p += 2;
                let x = self.expr()?;
                self.expect(x, a1)?;
                if op == Op::Range && !self.is(",") { return Err(self.err("range needs two numbers, for example range(1, 5); both ends are included")); }
                self.need(",")?;
                let y = self.expr()?;
                self.expect(y, a2)?;
                self.need(")")?;
                self.emit(op, 0)?;
                return Ok(ret);
            }
        }
        let n = self.name()?;
        if self.eat("(") {
            let ret = self.call(&n)?;
            if ret == Type::Void { return Err(self.err("function has no value")); }
            return self.postfix(ret);
        }
        if !self.vars.contains_key(&n) {
            if let Some((v, t)) = self.globals.get(&n).cloned() {
                self.constant(v)?;
                return Ok(t);
            }
        }
        let Some(&(slot, x)) = self.vars.get(&n) else { return Err(self.undefined(&n)) };
        self.emit(Op::Load, slot)?;
        self.postfix(x)
    }
    fn call(&mut self, n: &str) -> Res<Type> {
        let Some(&id) = self.names.get(n) else {
            let options: Vec<String> = self.names.keys().cloned().collect();
            return Err(self.err(&format!("unknown function: {n}{}{}", suggest(n, &options), foreign(n))));
        };
        let (params, ret) = (self.out.funcs[id].params.clone(), self.out.funcs[id].ret);
        for (k, want) in params.iter().enumerate() {
            if k > 0 { self.need(",")?; }
            let got = self.expr()?;
            self.expect(got, *want)?;
        }
        self.need(")")?;
        self.emit(Op::Call, id)?;
        Ok(ret)
    }
    fn piece(&mut self, s: String) -> Res<()> {
        self.constant(Value::Str(s))?;
        self.emit(Op::Write, 0)?;
        Ok(())
    }
    fn literal(&self) -> bool {
        let Some(next) = self.t.get(self.p + 1) else { return false };
        self.t[self.p].kind == 's' && next.kind == 'p' && (next.text == "," || next.text == ")")
    }
    fn element_attr(&mut self, tag: &str) -> Res<()> {
        let key = self.t[self.p].text.clone();
        self.p += 2;
        if tag == "style" {
            return Err(self.err("write styles as a block: 'style' then indented 'name: properties' lines, or 'style name: properties'"));
        }
        if (key.starts_with("on") || key == "href" || key == "src") && !self.literal() {
            return Err(self.err("this attribute accepts only a string literal"));
        }
        self.piece(format!(" {key}=\""))?;
        self.expr()?;
        self.emit(Op::Esc, 0)?;
        self.emit(Op::Write, 0)?;
        self.piece("\"".to_string())?;
        Ok(())
    }
    fn element_content(&mut self, raw: bool, empty: bool) -> Res<()> {
        if empty { return Err(self.err("this element cannot have content")); }
        if raw && !self.literal() { return Err(self.err("style and script accept only a string literal")); }
        self.interp = !raw;
        self.expr()?;
        self.interp = true;
        if !raw { self.emit(Op::Esc, 0)?; }
        self.emit(Op::Write, 0)?;
        Ok(())
    }
    fn element(&mut self, tag: &str) -> Res<()> {
        let raw = tag == "style" || tag == "script";
        let empty = EMPTY_TAGS.contains(&tag);
        self.piece(format!("<{tag}"))?;
        let mut args: Vec<(usize, usize, bool)> = Vec::new();
        let mut after = self.p;
        if self.eat("(") {
            let t = &self.t;
            let is_attr = |s: usize| t[s].kind == 'i' && t.get(s + 1).map_or(false, |x| x.kind == 'p' && x.text == ":");
            let (mut q, mut depth, mut start) = (self.p, 0usize, self.p);
            let close;
            loop {
                let tk = &t[q];
                if tk.kind == 'e' { return Err(fail(tk.line, "')' is missing")); }
                if tk.kind == 'p' {
                    match tk.text.as_str() {
                        "(" | "[" => depth += 1,
                        ")" | "]" if depth > 0 => depth -= 1,
                        ")" => {
                            if q > start { args.push((start, q, is_attr(start))); }
                            close = q;
                            break;
                        }
                        "," if depth == 0 => {
                            if q > start { args.push((start, q, is_attr(start))); }
                            start = q + 1;
                        }
                        _ => {}
                    }
                }
                q += 1;
            }
            after = close + 1;
        }
        for &(pos, stop, is_attr) in &args {
            if is_attr {
                self.p = pos;
                self.element_attr(tag)?;
                if self.p != stop { return Err(self.err("unexpected token in element arguments")); }
            }
        }
        self.piece(">".to_string())?;
        for &(pos, stop, is_attr) in &args {
            if !is_attr {
                self.p = pos;
                self.element_content(raw, empty)?;
                if self.p != stop { return Err(self.err("unexpected token in element arguments")); }
            }
        }
        self.p = after;
        if self.is("{") {
            if empty || raw { return Err(self.err("this element cannot have children")); }
            self.block()?;
            self.eat(";");
        } else {
            self.end()?;
        }
        if !empty { self.piece(format!("</{tag}>"))?; }
        Ok(())
    }
    fn undefined(&self, n: &str) -> String {
        let options: Vec<String> = self.vars.keys().chain(self.globals.keys()).chain(self.names.keys()).cloned().collect();
        self.err(&format!("undefined name: {n}{}{}", suggest(n, &options), foreign(n)))
    }
    fn end_loop(&mut self) {
        if let Some(l) = self.loops.pop() {
            for b in l.breaks { self.patch(b); }
        }
    }
    fn interpolate(&mut self, s: &str) -> Res<Type> {
        let b: Vec<char> = s.chars().collect();
        let (mut segs, mut lit, mut i): (Vec<(bool, String)>, String, usize) = (Vec::new(), String::new(), 0);
        while i < b.len() {
            if b[i] == '{' {
                if let Some(close) = b[i + 1..].iter().position(|&c| c == '}') {
                    let name: String = b[i + 1..i + 1 + close].iter().collect();
                    let known = self.vars.contains_key(&name) || self.globals.contains_key(&name);
                    if !name.is_empty() && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') && known {
                        if !lit.is_empty() { segs.push((false, std::mem::take(&mut lit))); }
                        segs.push((true, name));
                        i += close + 2;
                        continue;
                    }
                }
            }
            lit.push(b[i]);
            i += 1;
        }
        if !lit.is_empty() { segs.push((false, lit)); }
        if !segs.iter().any(|x| x.0) {
            self.constant(Value::Str(s.to_string()))?;
            return Ok(Type::Str);
        }
        for (k, (is_var, text)) in segs.iter().enumerate() {
            if *is_var {
                if let Some(&(slot, _)) = self.vars.get(text) { self.emit(Op::Load, slot)?; }
                else if let Some((v, _)) = self.globals.get(text).cloned() { self.constant(v)?; }
                self.emit(Op::ToText, 0)?;
            } else {
                self.constant(Value::Str(text.clone()))?;
            }
            if k > 0 { self.emit(Op::Add, 0)?; }
        }
        Ok(Type::Str)
    }
    fn signature(&mut self) -> Res<()> {
        let n = self.name()?;
        if self.names.contains_key(&n) { return Err(self.err(&format!("duplicate function: {n}"))); }
        let mut params = Vec::new();
        self.need("(")?;
        while !self.eat(")") {
            if !params.is_empty() { self.need(",")?; }
            self.name()?;
            self.need(":")?;
            params.push(self.type_name()?);
            if params.len() > 32 { return Err(self.err("invalid parameter")); }
        }
        let ret = if self.eat(":") { self.type_name()? } else { Type::Void };
        self.names.insert(n, self.out.funcs.len());
        self.out.funcs.push(Func { params, ret, entry: 0, slots: 0 });
        Ok(())
    }
    fn record_decl(&mut self, declare: bool) -> Res<()> {
        let n = self.name()?;
        if declare && (self.rec_names.contains_key(&n) || self.names.contains_key(&n)) {
            return Err(self.err(&format!("duplicate name: {n}")));
        }
        self.need("{")?;
        let mut fields: Vec<(String, Type)> = Vec::new();
        while !self.eat("}") {
            if self.end_of_file() { return Err(self.err("'}' is missing")); }
            let f = self.name()?;
            self.need(":")?;
            let t = self.type_name()?;
            if !matches!(t, Type::Num | Type::Str | Type::Bool) { return Err(self.err("record fields hold number, text or bool")); }
            if fields.iter().any(|x| x.0 == f) || fields.len() >= 32 { return Err(self.err("invalid or duplicate field")); }
            fields.push((f, t));
            self.eat(";");
        }
        if fields.is_empty() { return Err(self.err("a record needs at least one field")); }
        if declare {
            self.rec_names.insert(n, self.records.len());
            self.records.push(RecordDef { fields });
        }
        Ok(())
    }
    fn hoist(&mut self) -> Res<()> {
        let start = self.p;
        for pass in 0..2 {
            self.p = start;
            let mut depth = 0usize;
            while !self.end_of_file() {
                if self.is("{") { depth += 1; self.p += 1; }
                else if self.is("}") { depth = depth.saturating_sub(1); self.p += 1; }
                else if depth == 0 && pass == 0 && self.eat("record") { self.record_decl(true)?; }
                else if depth == 0 && pass == 1 && self.eat("fn") { self.signature()?; }
                else { self.p += 1; }
            }
        }
        self.p = start;
        Ok(())
    }
    fn field(&mut self, id: usize) -> Res<(usize, Type)> {
        if self.t[self.p].kind != 'i' { return Err(self.err("expected a field name")); }
        let f = self.t[self.p].text.clone();
        let Some(k) = self.records[id].fields.iter().position(|x| x.0 == f) else {
            let options: Vec<String> = self.records[id].fields.iter().map(|x| x.0.clone()).collect();
            return Err(self.err(&format!("unknown field: {f}{}", suggest(&f, &options))));
        };
        self.p += 1;
        Ok((k, self.records[id].fields[k].1))
    }
    fn postfix(&mut self, mut t: Type) -> Res<Type> {
        loop {
            if let Some(e) = t.elem() {
                if self.eat("[") {
                    let i = self.expr()?;
                    self.expect(i, Type::Num)?;
                    self.need("]")?;
                    self.emit(Op::Index, 0)?;
                    t = e;
                    continue;
                }
            }
            if let Type::Rec(id) = t {
                if self.is(".") {
                    self.p += 1;
                    let (k, ft) = self.field(id)?;
                    self.emit(Op::GetField, k)?;
                    t = ft;
                    continue;
                }
            }
            return Ok(t);
        }
    }
    fn load_cur(&mut self, c: &Cur) -> Res<()> {
        match *c {
            Cur::Field(slot, k) => {
                self.emit(Op::Load, slot)?;
                self.emit(Op::GetField, k)?;
            }
            Cur::IndexField(slot, tmp, k) => {
                self.emit(Op::Load, slot)?;
                self.emit(Op::Load, tmp)?;
                self.emit(Op::Index, 0)?;
                self.emit(Op::GetField, k)?;
            }
        }
        Ok(())
    }
    fn new_value(&mut self, vt: Type, cur: &Cur) -> Res<()> {
        let word = self.t[self.p].text.clone();
        if self.t[self.p].kind != 'p' { return Err(self.err("expected '=' or an assignment operator")); }
        self.p += 1;
        if word == "=" {
            let x = self.expr()?;
            return self.expect(x, vt);
        }
        let op = match word.as_str() {
            "+=" | "++" => Op::Add, "-=" | "--" => Op::Sub, "*=" => Op::Mul, "/=" => Op::Div, "%=" => Op::Mod,
            _ => return Err(self.err("expected '=' or an assignment operator")),
        };
        self.load_cur(cur)?;
        if word == "++" || word == "--" {
            self.expect(vt, Type::Num)?;
            self.constant(Value::Num(1.0))?;
        } else {
            let x = self.expr()?;
            self.expect(x, vt)?;
            if !(op == Op::Add && vt == Type::Str) { self.expect(vt, Type::Num)?; }
        }
        self.emit(op, 0)?;
        Ok(())
    }
    fn operator(&self) -> Option<(usize, Op)> {
        if self.t[self.p].kind != 'p' { return None; }
        Some(match self.t[self.p].text.as_str() {
            "==" => (0, Op::Eq), "!=" => (0, Op::Ne), "<" => (0, Op::Lt), "<=" => (0, Op::Le),
            ">" => (0, Op::Gt), ">=" => (0, Op::Ge), "+" => (1, Op::Add), "-" => (1, Op::Sub),
            "*" => (2, Op::Mul), "/" => (2, Op::Div), "%" => (2, Op::Mod),
            _ => return None,
        })
    }
    fn binary(&mut self, level: usize) -> Res<Type> {
        if level > 2 { return self.primary(); }
        let mut a = self.binary(level + 1)?;
        let mut count = 0;
        while let Some((l, op)) = self.operator() {
            if l != level { break; }
            count += 1;
            if count > if level == 0 { 1 } else { 1000 } {
                return Err(self.err("expression too long or chained comparison"));
            }
            self.p += 1;
            let b = self.binary(level + 1)?;
            self.expect(b, a)?;
            if op != Op::Eq && op != Op::Ne && !(op == Op::Add && a == Type::Str) {
                self.expect(a, Type::Num)?;
            }
            self.emit(op, 0)?;
            if level == 0 { a = Type::Bool; }
        }
        Ok(a)
    }
    fn expr(&mut self) -> Res<Type> { self.logic(0) }
    fn logic(&mut self, level: usize) -> Res<Type> {
        if level == 2 {
            if self.eat("not") {
                self.enter()?;
                let x = self.logic(2)?;
                self.depth -= 1;
                self.expect(x, Type::Bool)?;
                self.emit(Op::Not, 0)?;
                return Ok(Type::Bool);
            }
            return self.binary(0);
        }
        let word = if level == 0 { "or" } else { "and" };
        let mut a = self.logic(level + 1)?;
        while self.eat(word) {
            self.expect(a, Type::Bool)?;
            let jump = self.emit(if level == 0 { Op::JumpTrueKeep } else { Op::JumpFalseKeep }, 0)?;
            let b = self.logic(level + 1)?;
            self.expect(b, Type::Bool)?;
            self.patch(jump);
            a = Type::Bool;
        }
        Ok(a)
    }
    fn block(&mut self) -> Res<bool> {
        self.enter()?;
        self.need("{")?;
        let saved = self.vars.clone();
        let mut returns = false;
        while !self.is("}") {
            if self.end_of_file() { return Err(self.err("missing '}'")); }
            returns |= self.statement()?;
        }
        self.need("}")?;
        self.vars = saved;
        self.depth -= 1;
        Ok(returns)
    }
    fn end(&mut self) -> Res<()> {
        if self.eat(";") || self.is("}") || self.end_of_file() { Ok(()) } else { Err(self.err("expected ';'")) }
    }
    fn statement(&mut self) -> Res<bool> {
        self.enter()?;
        let returns = self.inner()?;
        self.depth -= 1;
        Ok(returns)
    }
    fn inner(&mut self) -> Res<bool> {
        if self.eat("if") {
            let c = self.expr()?;
            self.expect(c, Type::Bool)?;
            let skip = self.emit(Op::JumpFalse, 0)?;
            let a = self.block()?;
            let mut b = false;
            if self.eat("else") {
                let done = self.emit(Op::Jump, 0)?;
                self.patch(skip);
                b = if self.is("if") { self.statement()? } else { self.block()? };
                self.patch(done);
            } else {
                self.patch(skip);
            }
            return Ok(a && b);
        }
        if self.eat("while") {
            let top = self.out.code.len();
            let c = self.expr()?;
            self.expect(c, Type::Bool)?;
            let skip = self.emit(Op::JumpFalse, 0)?;
            self.loops.push(LoopCtx { breaks: Vec::new(), conts: Vec::new(), cont_to: Some(top) });
            self.block()?;
            self.emit(Op::Jump, top)?;
            self.patch(skip);
            self.end_loop();
            return Ok(false);
        }
        if self.eat("for") {
            let n = self.name()?;
            if self.vars.contains_key(&n) { return Err(self.err(&format!("name already in use: {n}"))); }
            self.need("in")?;
            let a = self.expr()?;
            if self.slots + 3 > 256 { return Err(self.err("too many variables")); }
            let (i, hi) = (self.slots, self.slots + 1);
            self.slots += 2;
            let saved = self.vars.clone();
            let (top, skip);
            if self.eat("..") {
                self.expect(a, Type::Num)?;
                self.emit(Op::Store, i)?;
                let b = self.expr()?;
                self.expect(b, Type::Num)?;
                self.emit(Op::Store, hi)?;
                self.vars.insert(n, (i, Type::Num));
                top = self.out.code.len();
                self.emit(Op::Load, i)?;
                self.emit(Op::Load, hi)?;
                self.emit(Op::Le, 0)?;
                skip = self.emit(Op::JumpFalse, 0)?;
            } else {
                let Some(e) = a.elem() else { return Err(self.err("for needs a range such as 1..5, or a list")) };
                self.emit(Op::Store, hi)?;
                self.constant(Value::Num(0.0))?;
                self.emit(Op::Store, i)?;
                let item = self.slots;
                self.slots += 1;
                self.vars.insert(n, (item, e));
                top = self.out.code.len();
                self.emit(Op::Load, i)?;
                self.emit(Op::Load, hi)?;
                self.emit(Op::Len, 0)?;
                self.emit(Op::Lt, 0)?;
                skip = self.emit(Op::JumpFalse, 0)?;
                self.emit(Op::Load, hi)?;
                self.emit(Op::Load, i)?;
                self.emit(Op::Index, 0)?;
                self.emit(Op::Store, item)?;
            }
            self.loops.push(LoopCtx { breaks: Vec::new(), conts: Vec::new(), cont_to: None });
            self.block()?;
            let conts = self.loops.last().map(|l| l.conts.clone()).unwrap_or_default();
            for c in conts { self.patch(c); }
            self.emit(Op::Load, i)?;
            self.constant(Value::Num(1.0))?;
            self.emit(Op::Add, 0)?;
            self.emit(Op::Store, i)?;
            self.emit(Op::Jump, top)?;
            self.patch(skip);
            self.end_loop();
            self.vars = saved;
            return Ok(false);
        }
        if self.is("import") { return Err(self.err("import works only when a file is run from the command line")); }
        if self.eat("push") {
            self.need("(")?;
            let n = self.name()?;
            let Some(&(slot, lt)) = self.vars.get(&n) else { return Err(self.err(&format!("undefined name: {n}"))) };
            let Some(e) = lt.elem() else { return Err(self.err("push needs a list")) };
            self.need(",")?;
            let x = self.expr()?;
            self.expect(x, e)?;
            self.need(")")?;
            self.emit(Op::Push, slot)?;
            self.end()?;
            return Ok(false);
        }
        if self.t[self.p].kind == 'i' && self.t[self.p + 1].text == "[" {
            let n = self.name()?;
            let Some(&(slot, lt)) = self.vars.get(&n) else { return Err(self.err(&format!("undefined name: {n}"))) };
            let Some(e) = lt.elem() else { return Err(self.err("only lists can be indexed")) };
            self.need("[")?;
            let i = self.expr()?;
            self.expect(i, Type::Num)?;
            self.need("]")?;
            if let (Type::Rec(id), true) = (e, self.is(".")) {
                self.p += 1;
                let (k, ft) = self.field(id)?;
                if self.slots >= 256 { return Err(self.err("too many variables")); }
                let tmp = self.slots;
                self.slots += 1;
                self.emit(Op::Store, tmp)?;
                self.emit(Op::Load, tmp)?;
                self.new_value(ft, &Cur::IndexField(slot, tmp, k))?;
                self.emit(Op::SetIndexField, slot * 32 + k)?;
                self.end()?;
                return Ok(false);
            }
            self.need("=")?;
            let x = self.expr()?;
            self.expect(x, e)?;
            self.emit(Op::SetIndex, slot)?;
            self.end()?;
            return Ok(false);
        }
        if self.is("fn") { return Err(self.err("functions are only allowed at top level")); }
        if self.eat("return") {
            let Some(id) = self.current else { return Err(self.err("'return' outside a function")) };
            let x = self.expr()?;
            self.expect(x, self.out.funcs[id].ret)?;
            self.emit(Op::Ret, 0)?;
            self.end()?;
            return Ok(true);
        }
        if self.is("print") || self.is("write") {
            let newline = self.is("print");
            self.p += 1;
            self.need("(")?;
            if self.eat(")") {
                if newline {
                    self.constant(Value::Str(String::new()))?;
                    self.emit(Op::Print, 0)?;
                }
                self.end()?;
                return Ok(false);
            }
            loop {
                self.expr()?;
                if self.eat(",") {
                    self.emit(Op::Write, 0)?;
                    self.piece(" ".to_string())?;
                } else {
                    self.need(")")?;
                    self.emit(if newline { Op::Print } else { Op::Write }, 0)?;
                    break;
                }
            }
            self.end()?;
            return Ok(false);
        }
        if self.is("record") { return Err(self.err("records can only be declared at the top level")); }
        if self.t[self.p].kind == 'i' && self.t[self.p + 1].text == "." {
            let n = self.name()?;
            let Some(&(slot, vt)) = self.vars.get(&n) else { return Err(self.undefined(&n)) };
            let Type::Rec(id) = vt else {
                return Err(self.err(if vt.elem().is_some() { "lists have no methods: use push(list, value), len(list) and list[i]" } else { "only records have fields" }));
            };
            self.need(".")?;
            let (k, ft) = self.field(id)?;
            self.new_value(ft, &Cur::Field(slot, k))?;
            self.emit(Op::SetField, slot * 32 + k)?;
            self.end()?;
            return Ok(false);
        }
        if self.eat("const") {
            if self.depth != 1 || self.current.is_some() { return Err(self.err("const is only allowed at the top level")); }
            let n = self.name()?;
            self.need("=")?;
            let neg = self.eat("-");
            let (kind, text) = (self.t[self.p].kind, self.t[self.p].text.clone());
            let (v, t) = match kind {
                'n' => {
                    let x: f64 = text.parse().map_err(|_| self.err("invalid number"))?;
                    (Value::Num(if neg { -x } else { x }), Type::Num)
                }
                's' if !neg => (Value::Str(text), Type::Str),
                'i' if !neg && (text == "true" || text == "false") => (Value::Bool(text == "true"), Type::Bool),
                _ => return Err(self.err("const needs a number, text or bool literal")),
            };
            self.p += 1;
            if self.globals.contains_key(&n) || self.names.contains_key(&n) { return Err(self.err(&format!("duplicate name: {n}"))); }
            self.globals.insert(n, (v, t));
            self.end()?;
            return Ok(false);
        }
        if self.is("break") || self.is("continue") {
            let is_break = self.is("break");
            self.p += 1;
            let Some(l) = self.loops.last() else { return Err(self.err("'break' and 'continue' only work inside a loop")) };
            let to = l.cont_to;
            let at = self.emit(Op::Jump, to.unwrap_or(0))?;
            if let Some(l) = self.loops.last_mut() {
                if is_break { l.breaks.push(at); } else if to.is_none() { l.conts.push(at); }
            }
            self.end()?;
            return Ok(false);
        }
        if self.t[self.p].kind == 'i' && self.t[self.p + 1].kind == 'p'
            && ["+=", "-=", "*=", "/=", "%=", "++", "--"].contains(&self.t[self.p + 1].text.as_str()) {
            let n = self.name()?;
            if self.globals.contains_key(&n) { return Err(self.err("cannot assign to a constant")); }
            let Some(&(slot, vt)) = self.vars.get(&n) else { return Err(self.undefined(&n)) };
            let word = self.t[self.p].text.clone();
            self.p += 1;
            self.emit(Op::Load, slot)?;
            let op = match word.as_str() {
                "+=" | "++" => Op::Add, "-=" | "--" => Op::Sub, "*=" => Op::Mul, "/=" => Op::Div, _ => Op::Mod,
            };
            if word == "++" || word == "--" {
                self.expect(vt, Type::Num)?;
                self.constant(Value::Num(1.0))?;
            } else {
                let x = self.expr()?;
                self.expect(x, vt)?;
                if !(op == Op::Add && vt == Type::Str) { self.expect(vt, Type::Num)?; }
            }
            self.emit(op, 0)?;
            self.emit(Op::Store, slot)?;
            self.end()?;
            return Ok(false);
        }
        if self.t[self.p].kind == 'i' && self.t[self.p + 1].kind == 'p' {
            let word = self.t[self.p].text.clone();
            let next = self.t[self.p + 1].text.clone();
            let is_function = self.names.contains_key(&word);
            if is_function && next == "(" {
                self.p += 2;
                if self.call(&word)? != Type::Void { return Err(self.err("function result is unused")); }
                self.emit(Op::Pop, 0)?;
                self.end()?;
                return Ok(false);
            }
            if !is_function && (next == "(" || next == "{") && TAGS.contains(&word.as_str()) {
                self.p += 1;
                self.element(&word)?;
                return Ok(false);
            }
        }
        if self.t[self.p].kind == 'i' && self.t[self.p + 1].text == "=" {
            let n = self.name()?;
            if self.globals.contains_key(&n) { return Err(self.err("cannot assign to a constant")); }
            self.need("=")?;
            let x = self.expr()?;
            let slot = match self.vars.get(&n).copied() {
                Some((slot, old)) => { self.expect(x, old)?; slot }
                None => {
                    if self.slots >= 256 { return Err(self.err("too many variables")); }
                    self.vars.insert(n, (self.slots, x));
                    self.slots += 1;
                    self.slots - 1
                }
            };
            self.emit(Op::Store, slot)?;
            self.end()?;
            return Ok(false);
        }
        self.expr()?;
        Err(self.err("incomplete statement"))
    }
    fn function(&mut self) -> Res<()> {
        let n = self.name()?;
        let fn_line = self.t[self.p - 1].line;
        let id = self.names[&n];
        let skip = self.emit(Op::Jump, 0)?;
        self.out.funcs[id].entry = self.out.code.len();
        let outer_vars = std::mem::take(&mut self.vars);
        let outer_slots = std::mem::replace(&mut self.slots, 0);
        let outer_loops = std::mem::take(&mut self.loops);
        self.need("(")?;
        let mut count = 0;
        while !self.eat(")") {
            if count > 0 { self.need(",")?; }
            let a = self.name()?;
            self.need(":")?;
            let x = self.type_name()?;
            if self.vars.insert(a, (self.slots, x)).is_some() { return Err(self.err("duplicate parameter")); }
            self.slots += 1;
            count += 1;
        }
        let ret = if self.eat(":") { self.type_name()? } else { Type::Void };
        self.current = Some(id);
        let returns = self.block()?;
        if ret == Type::Void {
            self.constant(Value::Bool(false))?;
            self.emit(Op::Ret, 0)?;
        } else if !returns {
            return Err(fail(fn_line, "function must 'return' on all paths"));
        }
        self.out.funcs[id].slots = self.slots;
        self.current = None;
        self.vars = outer_vars;
        self.slots = outer_slots;
        self.loops = outer_loops;
        self.patch(skip);
        Ok(())
    }
}

pub fn compile(src: &str) -> Res<Program> {
    let src = crate::layout::layout(src)?;
    let mut t = lex(&src)?;
    let n = t.len();
    let ok = n >= 6 && t[0].text == "_" && t[1].text == "<"
        && t[n - 4].text == ">" && t[n - 3].text == "/" && t[n - 2].text == "_";
    if !ok { return Err(fail(1, "internal error: program wrapper is missing")); }
    t.drain(n - 4..n - 1);
    let out = Program { code: Vec::new(), consts: Vec::new(), funcs: Vec::new(), slots: 0 };
    let mut c = Compiler { t, p: 2, out, vars: HashMap::new(), names: HashMap::new(), slots: 0, depth: 0, current: None, loops: Vec::new(), globals: HashMap::new(), interp: true, records: Vec::new(), rec_names: HashMap::new() };
    c.hoist()?;
    while !c.end_of_file() {
        if c.eat("fn") { c.function()?; } else if c.eat("record") { c.record_decl(false)?; } else { c.statement()?; }
    }
    c.emit(Op::Halt, 0)?;
    c.out.slots = c.slots;
    Ok(c.out)
}
