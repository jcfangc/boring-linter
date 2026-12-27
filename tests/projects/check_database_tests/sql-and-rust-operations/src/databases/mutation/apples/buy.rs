pub const BUY: &str =
    "UPDATE apples SET stock = stock - 1 WHERE id = $1 AND stock > 0 RETURNING stock;";
