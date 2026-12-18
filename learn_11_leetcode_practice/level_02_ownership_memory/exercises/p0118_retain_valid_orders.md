# Problem 0118: Prune Expired Orders

- **Difficulty:** Easy
- **Topics:** `Vec::retain`, in-place filtering, closures that capture `&mut`, order books
- **Source:** Original · [`Vec::retain`](https://doc.rust-lang.org/std/vec/struct.Vec.html#method.retain)

## Real-world context

**From job descriptions:** "order book, margin, liquidation"
([OKX: Rust Developer, Exchange OS Trading Engine](https://freehire.me/jobs/rust-developer-exchange-os-trading-engine-okx-a6tbmrqi)).

An order book removes filled and expired orders in place and publishes the removed ids as cancel
events.

## Problem

An `Order` has an `id`, a `price`, a remaining quantity `qty` and an expiry time `expires_at`.
Implement `prune_orders(orders: &mut Vec<Order>, now: u64) -> Vec<u64>`.

- Keep an order only if `qty > 0` **and** `expires_at > now`. Every other order is removed.
- Return the ids of the removed orders in their original order.
- Remove the orders in place with `retain`: use a closure that also records the removed ids.

## Examples

```text
Input:  orders = [id 1 (qty 5, expires 50), id 2 (qty 0, expires 50),
                  id 3 (qty 5, expires 10), id 4 (qty 1, expires 11)], now = 10
Output: [2, 3], and orders now holds ids [1, 4]
        (id 2 is filled, id 3 expires exactly at `now`, which is too late)

Input:  orders = [id 1 (qty 1, expires 99)], now = 0
Output: [], and orders is unchanged
```

## Constraints

- `orders` may be empty.
- Ids are unique.
- `now` is any `u64`.

## Hints

1. `Vec::retain` calls your closure once per element, in order, and keeps the elements for which
   it returns `true`.
2. The closure may capture a `Vec<u64>` by mutable reference (`FnMut`): push the id there when
   you decide to drop the order.

## Starter code

Write your code in [`src/practice/p0118_retain_valid_orders.rs`](../src/practice/p0118_retain_valid_orders.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0118
```

```rust
#[derive(Debug, Clone, PartialEq)]
pub struct Order {
    pub id: u64,
    pub price: u64,
    pub qty: u64,
    pub expires_at: u64,
}

pub fn prune_orders(orders: &mut Vec<Order>, now: u64) -> Vec<u64> {
    todo!("Write your solution here")
}
```

## Tests

<details>
<summary>Show the tests used to check your solution</summary>

```rust
#[cfg(test)]
mod tests {
    use super::*;

    fn o(id: u64, qty: u64, exp: u64) -> Order {
        Order {
            id,
            price: 100,
            qty,
            expires_at: exp,
        }
    }

    fn ids(orders: &[Order]) -> Vec<u64> {
        orders.iter().map(|x| x.id).collect()
    }

    #[test]
    fn example_removes_filled_and_expired_orders() {
        let mut v = vec![o(1, 5, 50), o(2, 0, 50), o(3, 5, 10), o(4, 1, 11)];
        assert_eq!(prune_orders(&mut v, 10), vec![2, 3]);
        assert_eq!(ids(&v), [1, 4]);
    }

    #[test]
    fn nothing_to_remove() {
        let mut v = vec![o(1, 1, 99)];
        assert!(prune_orders(&mut v, 0).is_empty());
        assert_eq!(v.len(), 1);
    }

    #[test]
    fn everything_removed() {
        let mut v = vec![o(7, 0, 1), o(8, 1, 1)];
        assert_eq!(prune_orders(&mut v, 5), vec![7, 8]);
        assert!(v.is_empty());
    }

    #[test]
    fn kept_orders_are_not_modified() {
        let mut v = vec![o(1, 5, 50), o(2, 0, 50)];
        prune_orders(&mut v, 10);
        assert_eq!(v, [o(1, 5, 50)]);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** decide `keep` for each order inside the `retain` closure, push the id of every dropped
order into a separate vector, and return that vector.

**Rust concepts:**
- `retain` takes an `FnMut(&T) -> bool`, so the closure can mutate captured state such as the
  `removed` vector.
- `retain` visits the elements front to back, so the recorded ids come out in the original
  order. It filters in place and does not allocate a second vector for the orders.

```rust
#[derive(Debug, Clone, PartialEq)]
pub struct Order {
    pub id: u64,
    pub price: u64,
    pub qty: u64,
    pub expires_at: u64,
}

pub fn prune_orders(orders: &mut Vec<Order>, now: u64) -> Vec<u64> {
    let mut removed = Vec::new();
    orders.retain(|order| {
        let keep = order.qty > 0 && order.expires_at > now;
        if !keep {
            removed.push(order.id);
        }
        keep
    });
    removed
}
```

Full tested solution: [`src/solutions/p0118_retain_valid_orders.rs`](../src/solutions/p0118_retain_valid_orders.rs)

</details>
