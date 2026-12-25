use std::time::{SystemTime, UNIX_EPOCH};

/// Ημέρες από 1970-01-01 -> (έτος, μήνας, ημέρα). Αλγόριθμος Hinnant.
fn civil_from_days(z: i64) -> (i64, u32, u32) {
    let z = z + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;                                     // [0, 146096]
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365; // [0, 399]
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);                // [0, 365]
    let mp = (5 * doy + 2) / 153;                                     // [0, 11]
    let d = doy - (153 * mp + 2) / 5 + 1;                             // [1, 31]
    let m = if mp < 10 { mp + 3 } else { mp - 9 };                    // [1, 12]
    (if m <= 2 { y + 1 } else { y }, m as u32, d as u32)
}

fn main() {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("Το ρολόι του συστήματος είναι πριν το 1970")
        .as_secs() as i64;

    let days = secs.div_euclid(86_400);            // ημέρες από 01/01/1970 (UTC)
    let (year, month, day) = civil_from_days(days);

    // 1970-01-01 ήταν Πέμπτη -> (days + 4) % 7, με 0 = Κυριακή (όπως η getDay())
    let my_day = (days + 4).rem_euclid(7) as u32;

    let msg = match my_day {
        1 => "Δευτέρα",
        2 => "Τρίτη",
        3 => "Τετάρτη",
        4 => "Πέμπτη",
        5 => "Παρασκευή",
        _ => "Καλό Σαββατοκύριακο",   // ισοδύναμο του default:, και με break (τέλος)
    };

    println!("{:02}/{:02}/{}", day, month, year);
    println!("{}", msg);
}
