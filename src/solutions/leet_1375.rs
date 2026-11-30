use std::collections::HashMap;

struct Cashier {
    prod_map: HashMap<i32, i32>,
    discount: i32,
    n: i32,
    curr_customer: i32,
}

/**
 * `&self` means the method takes an immutable reference.
 * If you need a mutable reference, change it to `&mut self` instead.
 */
/**
 * Your Cashier object will be instantiated and called as such:
 * let obj = Cashier::new(n, discount, products, prices);
 * let ret_1: f64 = obj.get_bill(product, amount);
 */
impl Cashier {
    fn new(n: i32, discount: i32, products: Vec<i32>, prices: Vec<i32>) -> Self {
        let len = products.len();
        let mut prod_map = HashMap::new();
        for i in 0..len {
            let (prod_id, price) = (products[i], prices[i]);
            prod_map.insert(prod_id, price);
        }

        Self {
            prod_map,
            discount,
            n,
            curr_customer: 0,
        }
    }

    fn get_bill(&mut self, product: Vec<i32>, amount: Vec<i32>) -> f64 {
        let len = product.len();
        let mut cost = 0f64;
        for i in 0..len {
            let (p, a) = (product[i], amount[i] as f64);
            let price = *self.prod_map.get(&p).unwrap() as f64;
            cost += price * a;
        }
        self.curr_customer = (self.curr_customer + 1) % self.n;
        if self.curr_customer == 0 {
            cost = cost * (100 - self.discount) as f64 / 100f64;
        }

        cost
    }
}
