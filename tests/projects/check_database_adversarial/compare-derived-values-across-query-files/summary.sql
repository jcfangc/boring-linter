select case when PAID_AT is null then 'Due' else 'Paid' end AS label from orders;
select count(*) from orders where exists (select 1 from PAYMENTS where PAYMENTS.order_id=orders.id);
select count(*) from accounts a join orders o on A.ID=O.account_id;
