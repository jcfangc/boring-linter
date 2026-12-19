SELECT r.number FROM buyers AS "Buyer" JOIN receipts r ON "Buyer".ticket = r.purchaser;
