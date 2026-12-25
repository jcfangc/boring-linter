fn inspect(items: &[Option<u8>]) {
    for item in items {
        if let Some(value) = item {
            match value {
                0 => continue,
                _ => break,
            }
        } else if items.is_empty() {
            return;
        } else {
            break;
        }
    }
    while let Some(_) = items.first() { break; }
    'poll: loop { break 'poll; }
}
