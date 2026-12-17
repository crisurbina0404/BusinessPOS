#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CartItem {
    pub product_id: i64,
    pub name: String,
    pub unit_price_cents: i64,
    pub quantity: i64,
}

#[derive(Default, Debug, PartialEq, Eq)]
pub struct Cart {
    pub items: Vec<CartItem>,
}

impl Cart {
    pub fn total_cents(&self) -> i64 {
        self.items
            .iter()
            .map(|item| item.unit_price_cents * item.quantity)
            .sum()
    }

    pub fn item_count(&self) -> i64 {
        self.items.iter().map(|item| item.quantity).sum()
    }

    pub fn add(&mut self, product_id: i64, name: impl Into<String>, unit_price_cents: i64) {
        if let Some(item) = self
            .items
            .iter_mut()
            .find(|item| item.product_id == product_id)
        {
            item.quantity += 1;
            return;
        }

        self.items.push(CartItem {
            product_id,
            name: name.into(),
            unit_price_cents,
            quantity: 1,
        });
    }

    pub fn change_quantity(&mut self, index: usize, delta: i64) -> Option<&CartItem> {
        let item = self.items.get_mut(index)?;
        item.quantity += delta;

        if item.quantity <= 0 {
            self.items.remove(index);
            return None;
        }

        self.items.get(index)
    }

    pub fn remove(&mut self, index: usize) {
        if index < self.items.len() {
            self.items.remove(index);
        }
    }

    pub fn clear(&mut self) {
        self.items.clear();
    }
}

pub fn parse_cents(input: &str) -> Option<i64> {
    let cleaned = input.trim().replace([' ', '\u{a0}'], "").replace('$', "");

    if cleaned.is_empty() || cleaned.starts_with('-') {
        return None;
    }

    let (whole_raw, fraction_raw) = split_money(&cleaned);
    if whole_raw.is_empty() || fraction_raw.len() > 2 {
        return None;
    }

    let whole: i64 = whole_raw.parse().ok()?;
    let fraction: i64 = match fraction_raw.len() {
        0 => 0,
        1 => fraction_raw.parse::<i64>().ok()? * 10,
        _ => fraction_raw.parse().ok()?,
    };

    whole.checked_mul(100)?.checked_add(fraction)
}

fn split_money(input: &str) -> (String, String) {
    let comma = input.rfind(',');
    let dot = input.rfind('.');

    match (comma, dot) {
        (Some(comma), Some(dot)) if comma > dot => (
            input[..comma].replace('.', ""),
            input[comma + 1..].to_string(),
        ),
        (Some(_), Some(dot)) => (input[..dot].replace(',', ""), input[dot + 1..].to_string()),
        (Some(comma), None) => (
            input[..comma].replace('.', ""),
            input[comma + 1..].to_string(),
        ),
        (None, Some(_)) if input.matches('.').count() > 1 => {
            (input.replace('.', ""), "0".to_string())
        }
        (None, Some(dot)) => (input[..dot].to_string(), input[dot + 1..].to_string()),
        (None, None) => (input.to_string(), "0".to_string()),
    }
}

pub fn format_cents(cents: i64) -> String {
    let sign = if cents < 0 { "-" } else { "" };
    let absolute = cents.unsigned_abs();
    let major = format_major(absolute / 100);
    let minor = absolute % 100;

    format!("{sign}{major},{minor:02}")
}

fn format_major(value: u64) -> String {
    let mut digits = value.to_string();
    let mut grouped = String::new();

    while digits.len() > 3 {
        let split = digits.len() - 3;
        grouped.insert_str(0, &digits[split..]);
        grouped.insert(0, '.');
        digits.truncate(split);
    }

    grouped.insert_str(0, &digits);
    grouped
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_money_without_floats() {
        assert_eq!(parse_cents("12"), Some(1200));
        assert_eq!(parse_cents("12,5"), Some(1250));
        assert_eq!(parse_cents("12.50"), Some(1250));
        assert_eq!(parse_cents("$ 1.234,56"), Some(123456));
        assert_eq!(parse_cents("0.99"), Some(99));
        assert_eq!(parse_cents("1.999"), None);
        assert_eq!(parse_cents("-1"), None);
        assert_eq!(parse_cents(""), None);
    }

    #[test]
    fn formats_money_with_grouping() {
        assert_eq!(format_cents(0), "0,00");
        assert_eq!(format_cents(99), "0,99");
        assert_eq!(format_cents(123456), "1.234,56");
        assert_eq!(format_cents(-123456), "-1.234,56");
    }

    #[test]
    fn cart_merges_and_recomputes_totals() {
        let mut cart = Cart::default();
        cart.add(1, "Agua", 150);
        cart.add(1, "Agua", 150);
        cart.add(2, "Pan", 275);

        assert_eq!(cart.total_cents(), 575);
        assert_eq!(cart.item_count(), 3);

        cart.change_quantity(0, -1);
        assert_eq!(cart.total_cents(), 425);
        assert_eq!(cart.item_count(), 2);

        cart.remove(0);
        assert_eq!(cart.total_cents(), 275);

        cart.clear();
        assert!(cart.items.is_empty());
    }
}
