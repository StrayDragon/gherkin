# language: zh-CN
@feature-tag
功能: 状态机对拍
  背景:
    假如 系统已启动
    而且 配置已加载

  @rule-tag
  规则: 状态转移
    场景大纲: 状态流转
      例子:
        | event | state |
        | start | idle  |
        | stop  | done  |

    场景: 带表格和文档字符串
      假如 数据如下
        | key | value |
        | a   | 1     |
      当 执行
      那么 输出
        """
        第一行
        第二行
        """
