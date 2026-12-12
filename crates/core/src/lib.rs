//! FXCalc core: arithmetic expression evaluation and offline currency
//! conversion against a bundled public exchange-rate snapshot
//! (see `rates.rs` for source, date, and units-per-EUR table).

include!("rates.rs");

fn rate_in_table(table: &[(&str, f64)], code: &str) -> Result<f64, String> {
    table
        .iter()
        .find(|(c, _)| *c == code)
        .map(|(_, r)| *r)
        .ok_or_else(|| format!("unknown currency code '{code}'"))
}

#[cfg(test)]
fn rate_per_eur(code: &str) -> Result<f64, String> {
    rate_in_table(RATES_PER_EUR, code)
}

/// Convert `amount` from currency `from` to currency `to` using `table` (units per 1 EUR).
pub fn convert_with(
    amount: f64,
    from: &str,
    to: &str,
    table: &[(&str, f64)],
) -> Result<f64, String> {
    if !amount.is_finite() {
        return Err("amount must be finite".to_string());
    }
    let from_rate = rate_in_table(table, &from.to_ascii_uppercase())?;
    let to_rate = rate_in_table(table, &to.to_ascii_uppercase())?;
    Ok(amount * to_rate / from_rate)
}

/// Convert `amount` from currency `from` to currency `to` using the bundled rates.
pub fn convert(amount: f64, from: &str, to: &str) -> Result<f64, String> {
    convert_with(amount, from, to, RATES_PER_EUR)
}

/// Convert `amount` from `from` into every currency in `table`, in table order.
pub fn convert_all_with(
    amount: f64,
    from: &str,
    table: &[(&'static str, f64)],
) -> Result<Vec<(&'static str, f64)>, String> {
    let mut out = Vec::with_capacity(table.len());
    for (code, _) in table {
        out.push((*code, convert_with(amount, from, code, table)?));
    }
    Ok(out)
}

/// Convert `amount` from `from` into every bundled currency, in table order.
pub fn convert_all(amount: f64, from: &str) -> Result<Vec<(&'static str, f64)>, String> {
    convert_all_with(amount, from, RATES_PER_EUR)
}

/// Broad region label for a currency code, used for picker filtering.
/// Returns "World" for basket/supranational codes (e.g. XDR).
pub fn region_for(code: &str) -> &'static str {
    match code {
        "EGP" | "AED" | "SAR" | "QAR" | "KWD" | "OMR" | "BHD" | "JOD" | "IQD"
        | "IRR" | "LBP" | "SYP" | "YER" | "TRY" => "Middle East",
        "EUR" | "GBP" | "CHF" | "SEK" | "NOK" | "DKK" | "ISK" | "CZK" | "PLN" | "HUF"
        | "RON" | "ALL" | "BAM" | "BGN" | "BYN" | "FOK" | "GGP" | "GIP" | "HRK" | "IMP"
        | "JEP" | "MDL" | "MKD" | "RSD" | "UAH" | "RUB" => "Europe",
        "USD" | "CAD" | "MXN" | "BRL" | "ARS" | "CLP" | "COP" | "PEN" | "UYU" | "PYG"
        | "BOB" | "VES" | "CLF" | "CRC" | "CUP" | "DOP" | "GTQ" | "GYD" | "HNL" | "HTG"
        | "JMD" | "NIO" | "PAB" | "TTD" | "BBD" | "BSD" | "BZD" | "KYD" | "XCD" | "ANG"
        | "AWG" | "XCG" | "SRD" | "FKP" | "BMD" => "Americas",
        "JPY" | "CNY" | "CNH" | "HKD" | "TWD" | "SGD" | "KRW" | "INR" | "BDT" | "PKR"
        | "LKR" | "NPR" | "BTN" | "IDR" | "MYR" | "PHP" | "THB" | "VND" | "KHR" | "LAK"
        | "MMK" | "MNT" | "MOP" | "AFN" | "KGS" | "KZT" | "TJS" | "TMT" | "UZS" | "AMD"
        | "AZN" | "BND" | "MVR" | "GEL" => "Asia",
        "ZAR" | "NGN" | "KES" | "MAD" | "DZD" | "ERN" | "ETB" | "GHS" | "GMD" | "GNF"
        | "LRD" | "LSL" | "NAD" | "SLE" | "SLL" | "SOS" | "SSP" | "STN" | "SZL" | "UGX"
        | "TZS" | "ZMW" | "ZWG" | "ZWL" | "AOA" | "BIF" | "BWP" | "CDF" | "CVE" | "DJF"
        | "KMF" | "LYD" | "MGA" | "MRU" | "MUR" | "MWK" | "MZN" | "RWF" | "SCR" | "SDG"
        | "SHP" | "TND" | "XAF" | "XOF" => "Africa",
        "AUD" | "NZD" | "FJD" | "PGK" | "SBD" | "TOP" | "VUV" | "WST" | "KID" | "TVD"
        | "XPF" => "Oceania",
        _ => "World",
    }
}

/// Common currency symbol for a code, or "" when there is no widely used one.
pub fn currency_symbol(code: &str) -> &'static str {
    match code {
        "USD" | "CAD" | "AUD" | "NZD" | "HKD" | "SGD" | "MXN" => "$",
        "BRL" => "R$",
        "EUR" => "€",
        "GBP" => "£",
        "JPY" | "CNY" | "CNH" => "¥",
        "INR" => "₹",
        "KRW" => "₩",
        "TRY" => "₺",
        "RUB" => "₽",
        "THB" => "฿",
        "ILS" => "₪",
        "EGP" => "E£",
        "AED" => "DH",
        "SAR" => "SR",
        "QAR" => "QR",
        "KWD" => "KD",
        "OMR" => "RO",
        "BHD" => "BD",
        "JOD" => "JD",
        "ZAR" => "R",
        "CHF" => "Fr",
        "SEK" | "NOK" | "DKK" | "ISK" => "kr",
        "PLN" => "zł",
        "CZK" => "Kč",
        "HUF" => "Ft",
        _ => "",
    }
}

/// Minor-unit decimal places conventionally used for display.
pub fn decimals_for(code: &str) -> usize {
    match code.to_ascii_uppercase().as_str() {
        "JPY" | "KRW" | "IDR" | "HUF" | "VND" | "CLP" | "ISK" => 0,
        _ => 2,
    }
}

/// Format a converted amount for display in the given currency.
pub fn format_currency(amount: f64, code: &str) -> String {
    format!("{:.*}", decimals_for(code), amount)
}

/// Format a calculator result: integers plain, fractions trimmed to 10 decimals.
pub fn format_result(v: f64) -> String {
    if v == 0.0 {
        return "0".to_string();
    }
    if v.fract() == 0.0 && v.abs() < 1e15 {
        return format!("{}", v as i64);
    }
    let s = format!("{v:.10}");
    let s = s.trim_end_matches('0').trim_end_matches('.');
    if s == "-0" {
        "0".to_string()
    } else {
        s.to_string()
    }
}

// ---------------------------------------------------------------------------
// Expression evaluation
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq)]
enum Tok {
    Num(f64),
    Plus,
    Minus,
    Star,
    Slash,
    LParen,
    RParen,
    Percent,
    Caret,
    Bang,
    Func(&'static str),
}

fn tokenize(input: &str) -> Result<Vec<Tok>, String> {
    let chars: Vec<char> = input.chars().collect();
    let mut toks = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        match chars[i] {
            ' ' | '\t' => i += 1,
            '0'..='9' | '.' => {
                let start = i;
                while i < chars.len() && (chars[i].is_ascii_digit() || chars[i] == '.') {
                    i += 1;
                }
                let text: String = chars[start..i].iter().collect();
                if text.matches('.').count() > 1 || text == "." {
                    return Err(format!("invalid number '{text}'"));
                }
                let v: f64 = text
                    .parse()
                    .map_err(|_| format!("invalid number '{text}'"))?;
                toks.push(Tok::Num(v));
            }
            '+' => {
                toks.push(Tok::Plus);
                i += 1;
            }
            '-' | '−' => {
                toks.push(Tok::Minus);
                i += 1;
            }
            '*' | '×' | 'x' => {
                toks.push(Tok::Star);
                i += 1;
            }
            '/' | '÷' => {
                toks.push(Tok::Slash);
                i += 1;
            }
            '(' => {
                toks.push(Tok::LParen);
                i += 1;
            }
            ')' => {
                toks.push(Tok::RParen);
                i += 1;
            }
            '%' => {
                toks.push(Tok::Percent);
                i += 1;
            }
            '^' => {
                toks.push(Tok::Caret);
                i += 1;
            }
            '!' => {
                toks.push(Tok::Bang);
                i += 1;
            }
            '\u{3c0}' => {
                toks.push(Tok::Num(std::f64::consts::PI));
                i += 1;
            }
            '\u{221a}' => {
                toks.push(Tok::Func("sqrt"));
                i += 1;
            }
            other if other.is_ascii_alphabetic() => {
                let start = i;
                while i < chars.len() && chars[i].is_ascii_alphabetic() {
                    i += 1;
                }
                let name_raw: String = chars[start..i].iter().collect();
                let name = name_raw.to_ascii_lowercase();
                match name.as_str() {
                    "pi" => toks.push(Tok::Num(std::f64::consts::PI)),
                    "tau" => toks.push(Tok::Num(std::f64::consts::TAU)),
                    "e" => toks.push(Tok::Num(std::f64::consts::E)),
                    "sin" => toks.push(Tok::Func("sin")),
                    "cos" => toks.push(Tok::Func("cos")),
                    "tan" => toks.push(Tok::Func("tan")),
                    "asin" => toks.push(Tok::Func("asin")),
                    "acos" => toks.push(Tok::Func("acos")),
                    "atan" => toks.push(Tok::Func("atan")),
                    "sinh" => toks.push(Tok::Func("sinh")),
                    "cosh" => toks.push(Tok::Func("cosh")),
                    "tanh" => toks.push(Tok::Func("tanh")),
                    "ln" => toks.push(Tok::Func("ln")),
                    "log" | "log10" => toks.push(Tok::Func("log")),
                    "sqrt" => toks.push(Tok::Func("sqrt")),
                    "cbrt" => toks.push(Tok::Func("cbrt")),
                    "abs" => toks.push(Tok::Func("abs")),
                    "exp" => toks.push(Tok::Func("exp")),
                    _ => return Err(format!("unknown name '{name_raw}'")),
                }
            }
            other => return Err(format!("unexpected character '{other}'")),
        }
    }
    Ok(toks)
}

struct Parser {
    toks: Vec<Tok>,
    pos: usize,
    degrees: bool,
}

impl Parser {
    fn peek(&self) -> Option<&Tok> {
        self.toks.get(self.pos)
    }
    fn next(&mut self) -> Option<Tok> {
        let t = self.toks.get(self.pos).cloned();
        if t.is_some() {
            self.pos += 1;
        }
        t
    }

    fn parse_expr(&mut self) -> Result<f64, String> {
        let mut value = self.parse_term()?;
        loop {
            match self.peek() {
                Some(Tok::Plus) => {
                    self.next();
                    value += self.parse_term()?;
                }
                Some(Tok::Minus) => {
                    self.next();
                    value -= self.parse_term()?;
                }
                _ => break,
            }
        }
        Ok(value)
    }

    fn parse_term(&mut self) -> Result<f64, String> {
        let mut value = self.parse_factor()?;
        loop {
            match self.peek() {
                Some(Tok::Star) => {
                    self.next();
                    value *= self.parse_factor()?;
                }
                Some(Tok::Slash) => {
                    self.next();
                    let rhs = self.parse_factor()?;
                    if rhs == 0.0 {
                        return Err("division by zero".to_string());
                    }
                    value /= rhs;
                }
                Some(Tok::Num(_)) | Some(Tok::Func(_)) | Some(Tok::LParen) => {
                    value *= self.parse_factor()?;
                }
                _ => break,
            }
        }
        Ok(value)
    }

    fn parse_factor(&mut self) -> Result<f64, String> {
        if matches!(self.peek(), Some(Tok::Minus)) {
            self.next();
            return Ok(-self.parse_power()?);
        }
        if matches!(self.peek(), Some(Tok::Plus)) {
            self.next();
            return Ok(self.parse_power()?);
        }
        self.parse_power()
    }

    fn parse_power(&mut self) -> Result<f64, String> {
        let primary = self.parse_primary()?;
        let base = self.parse_postfix(primary)?;
        if matches!(self.peek(), Some(Tok::Caret)) {
            self.next();
            let exp = self.parse_factor()?;
            let v = base.powf(exp);
            if !v.is_finite() {
                return Err("result out of range".to_string());
            }
            return self.parse_postfix(v);
        }
        Ok(base)
    }

    fn parse_postfix(&mut self, mut v: f64) -> Result<f64, String> {
        loop {
            match self.peek() {
                Some(Tok::Percent) => {
                    self.next();
                    v /= 100.0;
                }
                Some(Tok::Bang) => {
                    self.next();
                    if v < 0.0 || v.fract() != 0.0 || v > 170.0 {
                        return Err("factorial needs a whole number from 0 to 170".to_string());
                    }
                    let mut r = 1.0;
                    for i in 2..=(v as u64) {
                        r *= i as f64;
                    }
                    v = r;
                }
                _ => break,
            }
        }
        Ok(v)
    }

    fn parse_primary(&mut self) -> Result<f64, String> {
        match self.next() {
            Some(Tok::Num(n)) => Ok(n),
            Some(Tok::LParen) => {
                let v = self.parse_expr()?;
                match self.next() {
                    Some(Tok::RParen) => Ok(v),
                    _ => Err("missing closing parenthesis".to_string()),
                }
            }
            Some(Tok::Func(name)) => {
                if !matches!(self.next(), Some(Tok::LParen)) {
                    return Err(format!("missing '(' after {name}"));
                }
                let arg = self.parse_expr()?;
                match self.next() {
                    Some(Tok::RParen) => apply_function(name, arg, self.degrees),
                    _ => Err(format!("missing closing parenthesis after {name}(")),
                }
            }
            Some(t) => Err(format!("unexpected token {t:?}")),
            None => Err("unexpected end of expression".to_string()),
        }
    }
}

fn apply_function(name: &str, arg: f64, degrees: bool) -> Result<f64, String> {
    let to_rad = |v: f64| if degrees { v.to_radians() } else { v };
    let from_rad = |v: f64| if degrees { v.to_degrees() } else { v };
    let v = match name {
        "sin" => to_rad(arg).sin(),
        "cos" => to_rad(arg).cos(),
        "tan" => to_rad(arg).tan(),
        "sinh" => arg.sinh(),
        "cosh" => arg.cosh(),
        "tanh" => arg.tanh(),
        "asin" => {
            if !(-1.0..=1.0).contains(&arg) {
                return Err("asin needs a value from -1 to 1".to_string());
            }
            from_rad(arg.asin())
        }
        "acos" => {
            if !(-1.0..=1.0).contains(&arg) {
                return Err("acos needs a value from -1 to 1".to_string());
            }
            from_rad(arg.acos())
        }
        "atan" => from_rad(arg.atan()),
        "ln" => {
            if arg <= 0.0 {
                return Err("ln needs a value above 0".to_string());
            }
            arg.ln()
        }
        "log" => {
            if arg <= 0.0 {
                return Err("log needs a value above 0".to_string());
            }
            arg.log10()
        }
        "sqrt" => {
            if arg < 0.0 {
                return Err("sqrt needs a value from 0 up".to_string());
            }
            arg.sqrt()
        }
        "cbrt" => arg.cbrt(),
        "abs" => arg.abs(),
        "exp" => arg.exp(),
        _ => return Err(format!("unknown function '{name}'")),
    };
    if v.is_finite() {
        Ok(v)
    } else {
        Err("result out of range".to_string())
    }
}

/// Evaluate an arithmetic expression: `+ - * / ( )`, unary +/-, postfix `%`.
/// `×`, `÷`, `−` and `x` are accepted as aliases for `*`, `/`, `-`.
pub fn eval_expression(input: &str) -> Result<f64, String> {
    eval_expression_degrees(input, true)
}

/// Evaluate an arithmetic expression, interpreting trig arguments and
/// inverse-trig results in degrees (true) or radians (false).
pub fn eval_expression_degrees(input: &str, degrees: bool) -> Result<f64, String> {
    let toks = tokenize(input)?;
    if toks.is_empty() {
        return Err("empty expression".to_string());
    }
    let mut parser = Parser {
        toks,
        pos: 0,
        degrees,
    };
    let value = parser.parse_expr()?;
    if parser.pos != parser.toks.len() {
        return Err(format!(
            "unexpected trailing token {:?}",
            parser.toks[parser.pos]
        ));
    }
    if value.is_finite() {
        Ok(value)
    } else {
        Err("result out of range".to_string())
    }
}

/// Evaluate an expression against table, also accepting a trailing
/// currency conversion: 100 USD in EUR, 100 USD to EUR, 100 USD -> EUR.
pub fn eval_expression_with_table(
    input: &str,
    table: &[(&str, f64)],
) -> Result<f64, String> {
    eval_expression_with_table_degrees(input, table, true)
}

/// eval_expression_with_table with an explicit angle mode.
pub fn eval_expression_with_table_degrees(
    input: &str,
    table: &[(&str, f64)],
    degrees: bool,
) -> Result<f64, String> {
    let trimmed = input.trim();
    let lower = trimmed.to_ascii_lowercase();
    let mut candidates: Vec<(usize, usize)> = Vec::new();
    for sep in [" in ", " to "] {
        if let Some(idx) = lower.rfind(sep) {
            candidates.push((idx, sep.len()));
        }
    }
    if let Some(idx) = lower.rfind("->") {
        candidates.push((idx, 2));
    }
    candidates.sort_by(|a, b| b.0.cmp(&a.0));
    for (idx, len) in candidates {
        let rhs = trimmed[idx + len..].trim().to_ascii_uppercase();
        if rhs.len() != 3
            || !rhs.bytes().all(|b| b.is_ascii_alphabetic())
            || rate_in_table(table, &rhs).is_err()
        {
            continue;
        }
        let lhs = trimmed[..idx].trim_end();
        if lhs.len() < 4 {
            continue;
        }
        let from_start = lhs.len() - 3;
        if !lhs.is_char_boundary(from_start) {
            continue;
        }
        let from = lhs[from_start..].to_ascii_uppercase();
        if !from.bytes().all(|b| b.is_ascii_alphabetic())
            || rate_in_table(table, &from).is_err()
        {
            continue;
        }
        let amount_expr = lhs[..from_start].trim();
        if amount_expr.is_empty() {
            return Err("missing amount before currency".to_string());
        }
        let amount = eval_expression_degrees(amount_expr, degrees)?;
        return convert_with(amount, &from, &rhs, table);
    }
    eval_expression_degrees(trimmed, degrees)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn eval_ok(s: &str) -> f64 {
        eval_expression(s).unwrap_or_else(|e| panic!("eval({s:?}) failed: {e}"))
    }

    #[test]
    fn arithmetic() {
        assert_eq!(eval_ok("2+3*4"), 14.0);
        assert_eq!(eval_ok("(2+3)*4"), 20.0);
        assert_eq!(eval_ok("10/4"), 2.5);
        assert_eq!(eval_ok("1.5*2"), 3.0);
        assert_eq!(eval_ok("19.99*2"), 39.98);
    }

    #[test]
    fn unary_and_percent() {
        assert_eq!(eval_ok("-5+3"), -2.0);
        assert_eq!(eval_ok("50%"), 0.5);
        assert_eq!(eval_ok("200*10%"), 20.0);
    }

    #[test]
    fn unicode_operators() {
        assert_eq!(eval_ok("3×4÷2"), 6.0);
    }


    #[test]
    fn scientific() {
        assert_eq!(eval_ok("2^10"), 1024.0);
        assert_eq!(eval_ok("2^3^2"), 512.0);
        assert_eq!(eval_ok("-2^2"), -4.0);
        assert_eq!(eval_ok("5!"), 120.0);
        assert_eq!(eval_ok("sqrt(16)"), 4.0);
        assert_eq!(eval_ok("log(100)"), 2.0);
        assert_eq!(eval_ok("sin(90)"), 1.0);
        assert_eq!(eval_ok("cos(0)"), 1.0);
        assert!((eval_ok("tan(45)") - 1.0).abs() < 1e-12);
        assert_eq!(eval_ok("asin(1)"), 90.0);
        assert!((eval_ok("ln(e)") - 1.0).abs() < 1e-12);
        assert!((eval_expression_degrees("sin(pi/2)", false).unwrap() - 1.0).abs() < 1e-12);
        assert!((eval_ok("2pi") - 2.0 * std::f64::consts::PI).abs() < 1e-12);
        for bad in ["sqrt(-1)", "log(0)", "ln(-2)", "asin(2)", "2.5!", "9^999"] {
            assert!(eval_expression(bad).is_err(), "expected error for {bad:?}");
        }
    }

    #[test]
    fn unit_expressions() {
        let want = convert(100.0, "USD", "EUR").unwrap();
        let got = eval_expression_with_table("100 USD in EUR", RATES_PER_EUR).unwrap();
        assert!((got - want).abs() < 1e-9, "got {got}, want {want}");
        let got = eval_expression_with_table("100 USD to EUR", RATES_PER_EUR).unwrap();
        assert!((got - want).abs() < 1e-9);
        let got = eval_expression_with_table("(50+50) USD -> EUR", RATES_PER_EUR).unwrap();
        assert!((got - want).abs() < 1e-9);
        let got = eval_expression_with_table("10 EUR in USD", RATES_PER_EUR).unwrap();
        let want = convert(10.0, "EUR", "USD").unwrap();
        assert!((got - want).abs() < 1e-9);
        assert!(eval_expression_with_table("100 USD in XXX", RATES_PER_EUR).is_err());
        assert!(eval_expression_with_table("USD in EUR", RATES_PER_EUR).is_err());
        assert_eq!(eval_expression_with_table("2+3", RATES_PER_EUR).unwrap(), 5.0);
    }

    #[test]
    fn errors() {
        for bad in ["", "2+", "2**3", "(2+3", "2+3)", "abc", "2..3", "."] {
            assert!(eval_expression(bad).is_err(), "expected error for {bad:?}");
        }
        assert_eq!(eval_expression("1/0"), Err("division by zero".to_string()));
    }

    #[test]
    fn float_formatting() {
        assert_eq!(format_result(eval_ok("0.1+0.2")), "0.3");
        assert_eq!(format_result(42.0), "42");
        assert_eq!(format_result(2.5), "2.5");
        assert_eq!(format_result(-0.0), "0");
    }

    #[test]
    fn conversion() {
        let usd_per_eur = rate_per_eur("USD").unwrap();
        let eur = convert(usd_per_eur, "USD", "EUR").unwrap();
        assert!((eur - 1.0).abs() < 1e-9, "got {eur}");
        assert_eq!(convert(1.0, "EUR", "USD").unwrap(), usd_per_eur);
        assert_eq!(
            convert(1.0, "EUR", "JPY").unwrap(),
            rate_per_eur("JPY").unwrap()
        );
        // Round trip through a cross rate.
        let jpy = convert(250.0, "USD", "JPY").unwrap();
        let back = convert(jpy, "JPY", "USD").unwrap();
        assert!((back - 250.0).abs() < 1e-9, "got {back}");
        assert!(convert(1.0, "USD", "XXX").is_err());
        assert!(convert(f64::NAN, "USD", "EUR").is_err());
    }

    #[test]
    fn convert_all_covers_table() {
        let all = convert_all(1.0, "EUR").unwrap();
        assert_eq!(all.len(), RATES_PER_EUR.len());
        assert_eq!(all[0], ("EUR", 1.0));
        let usd = rate_per_eur("USD").unwrap();
        assert!(all.iter().any(|(c, v)| *c == "USD" && *v == usd));
    }

    #[test]
    fn convert_all_with_uses_override_table() {
        let mut table: Vec<(&str, f64)> = RATES_PER_EUR.to_vec();
        for entry in table.iter_mut() {
            if entry.0 == "USD" {
                entry.1 = 1.25;
            }
        }
        let all = convert_all_with(100.0, "EUR", &table).unwrap();
        assert_eq!(all.iter().find(|(c, _)| *c == "USD").unwrap().1, 125.0);
        let back = convert_with(125.0, "USD", "EUR", &table).unwrap();
        assert!((back - 100.0).abs() < 1e-9);
    }

    #[test]
    fn currency_formatting() {
        assert_eq!(format_currency(123.456, "USD"), "123.46");
        assert_eq!(format_currency(123.6, "JPY"), "124");
        assert_eq!(format_currency(1435.52, "KRW"), "1436");
    }

    #[test]
    fn symbols() {
        assert_eq!(currency_symbol("USD"), "$");
        assert_eq!(currency_symbol("EUR"), "€");
        assert_eq!(currency_symbol("GBP"), "£");
        assert_eq!(currency_symbol("JPY"), "¥");
        assert_eq!(currency_symbol("EGP"), "E£");
        assert_eq!(currency_symbol("XDR"), "");
    }

    #[test]
    fn snapshot_sanity() {
        assert!(RATES_PER_EUR.len() >= 160, "only {} currencies", RATES_PER_EUR.len());
        assert!(RATES_PER_EUR.iter().all(|(_, r)| *r > 0.0));
        assert_eq!(RATE_DATE.len(), 10);
        // Middle East currencies are bundled and ordered near the front.
        for code in [
            "EGP", "AED", "SAR", "QAR", "KWD", "OMR", "BHD", "JOD", "IQD",
        ] {
            assert!(rate_per_eur(code).is_ok(), "missing {code}");
            let pos = RATES_PER_EUR.iter().position(|(c, _)| *c == code).unwrap();
            assert!(pos < 20, "{code} at position {pos}, expected near front");
        }
    }

    #[test]
    fn regions() {
        assert_eq!(region_for("EGP"), "Middle East");
        assert_eq!(region_for("AED"), "Middle East");
        assert_eq!(region_for("EUR"), "Europe");
        assert_eq!(region_for("GBP"), "Europe");
        assert_eq!(region_for("USD"), "Americas");
        assert_eq!(region_for("BRL"), "Americas");
        assert_eq!(region_for("JPY"), "Asia");
        assert_eq!(region_for("INR"), "Asia");
        assert_eq!(region_for("ZAR"), "Africa");
        assert_eq!(region_for("NGN"), "Africa");
        assert_eq!(region_for("AUD"), "Oceania");
        assert_eq!(region_for("NZD"), "Oceania");
        assert_eq!(region_for("XDR"), "World");
        // Every bundled code maps to a named region (World is the fallback).
        for (code, _) in RATES_PER_EUR {
            assert!(!region_for(code).is_empty(), "{code} has no region");
        }
    }
}
