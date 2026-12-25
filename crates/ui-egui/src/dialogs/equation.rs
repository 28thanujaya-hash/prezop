pub(super) fn pretty_equation(s: &str) -> String {
    let sup = |c: char| match c {
        '0' => '⁰',
        '1' => '¹',
        '2' => '²',
        '3' => '³',
        '4' => '⁴',
        '5' => '⁵',
        '6' => '⁶',
        '7' => '⁷',
        '8' => '⁸',
        '9' => '⁹',
        'n' => 'ⁿ',
        'i' => 'ⁱ',
        '+' => '⁺',
        '-' => '⁻',
        _ => c,
    };
    let mut out = String::new();
    let mut chars = s.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            // A power is a sign and a number, or one letter, or a {group}: in a^2+b^2 the + stays on the line.
            '^' => {
                if chars.peek() == Some(&'{') {
                    chars.next();
                    for n in chars.by_ref() {
                        if n == '}' {
                            break;
                        }
                        out.push(sup(n));
                    }
                    continue;
                }
                if let Some(&n) = chars.peek()
                    && (n == '+' || n == '-')
                {
                    out.push(sup(n));
                    chars.next();
                }
                match chars.peek() {
                    Some(&n) if n.is_ascii_digit() => {
                        while let Some(&d) = chars.peek()
                            && d.is_ascii_digit()
                        {
                            out.push(sup(d));
                            chars.next();
                        }
                    }
                    Some(&n) if n.is_ascii_alphabetic() => {
                        out.push(sup(n));
                        chars.next();
                    }
                    _ => {}
                }
            }
            '*' => out.push('·'),
            _ => out.push(c),
        }
    }
    out.replace("sqrt", "√").replace("<=", "≤").replace(">=", "≥").replace("!=", "≠").replace("pi", "π").replace("+-", "±")
}

#[cfg(test)]
mod tests {
    use super::pretty_equation;

    #[test]
    fn a_power_ends_before_the_next_sign() {
        assert_eq!(pretty_equation("a^2+b^2=c^2"), "a²+b²=c²");
        assert_eq!(pretty_equation("x^-1"), "x⁻¹");
        assert_eq!(pretty_equation("e^{n+1}"), "eⁿ⁺¹");
        assert_eq!(pretty_equation("10^23"), "10²³");
    }
}
