impl Solution {
    pub fn traffic_signal(timer: i32) -> String {
        if timer == 0 {
            return "Green".to_string();
        }
        if timer == 30 {
            return "Orange".to_string();
        }
        if 30 < timer && timer <= 90 {
            return "Red".to_string();
        }
        "Invalid".to_string()
    }
}
