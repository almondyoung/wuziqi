/// 日志中间件
pub struct LoggingMiddleware;

impl LoggingMiddleware {
    pub const fn new() -> Self {
        LoggingMiddleware
    }
}

impl Default for LoggingMiddleware {
    fn default() -> Self {
        Self::new()
    }
}
