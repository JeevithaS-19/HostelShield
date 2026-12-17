fn calculate_allowed(total: u64, blocked: u64) -> u64 {
    total - blocked
}

fn update_server_name(name: &mut String) {
    name.push_str(" DNS Server");
}

fn main() {
    let mut server_name = String::from("HostelShield");
    let mut total_requests: u64 = 1000;
    let mut blocked_requests: u64 = 200;

    update_server_name(&mut server_name);

    total_requests += 50;
    blocked_requests += 15;

    let allowed_requests = calculate_allowed(total_requests, blocked_requests);

    println!("========== HOSTELSHIELD ==========");
    println!("Server: {}", server_name);
    println!("Total Requests: {}", total_requests);
    println!("Blocked Requests: {}", blocked_requests);
    println!("Allowed Requests: {}", allowed_requests);
    println!("==================================");
}
