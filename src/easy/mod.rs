/// [Is palindrome: easy](https://leetcode.com/problems/palindrome-number/)
pub fn is_palindrome(x: i32) -> bool {
    if x.is_negative() {
        return false;
    }
    if x / 10 == 0 {
        return true;
    }

    let digits = (1..=31)
        .find(|i| x as u64 % 10u64.pow(*i) == x as u64)
        .unwrap();

    let mut inv_order = x % 10 * 10i32.pow(digits - 1);
    //inv_order.push(x / 1 % 10);

    (1..digits)
        .find(|j| {
            let value = x / 10i32.pow(*j) % 10 * 10i32.pow(digits - j - 1);
            //inv_order.push(value);
            inv_order += value;

            inv_order == x
        })
        .is_some()

    //inv_order == x
}

/// [Search Insert Position](https://leetcode.com/problems/search-insert-position/)
pub fn search_insert(nums: Vec<i32>, target: i32) -> i32 {
    nums.iter()
        .enumerate()
        .find(|(_, value)| target <= **value)
        .unwrap_or((nums.len(), &0))
        .0 as i32
}
