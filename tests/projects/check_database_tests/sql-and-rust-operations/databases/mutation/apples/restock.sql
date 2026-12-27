UPDATE apples SET stock = stock + $1 WHERE id = $2 RETURNING stock;
