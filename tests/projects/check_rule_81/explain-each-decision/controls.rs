fn inspect(items: &[Option<u8>]) {
    // 每个采样点只能消费一次。
    for item in items {
        // boring:reason[25] 丢包标记随采样点变化，需要逐项确认。
        if let Some(value) = item {
            // 零值是帧边界，后续采样属于下一帧。
            match value {
                // 空帧不参与统计。
                0 => continue,
                // 找到第一条有效数据就可以停止了。
                _ => break,
            }
        } else {
            // 丢包会使当前帧无效。
            break;
        }
    }
}
