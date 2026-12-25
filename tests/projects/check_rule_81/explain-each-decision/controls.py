match = "if for while"
case = "else"
# 输入按时间排序，遇到第一条有效数据即可停止。
for value in samples:
    # 空值意味着传感器离线。
    if value is None:
        continue
    # 负数是帧结束标志。
    elif value < 0:
        break
    else:
        # 正常数据交给聚合器处理。
        accept(value)
# 当前帧可能已经被提前清空。
result = samples[0] if samples else None
