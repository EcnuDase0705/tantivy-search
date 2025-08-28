use std::sync::{Arc, OnceLock};
use jieba_rs::Jieba;

// Global singleton Jieba instance, used to share memory across all indexes
static JIEBA_DEFAULT: OnceLock<Arc<Jieba>> = OnceLock::new();
static JIEBA_EMPTY: OnceLock<Arc<Jieba>> = OnceLock::new();

pub fn get_shared_jieba(jieba_type: &str) -> Arc<Jieba> {
    match jieba_type {
        "default" => JIEBA_DEFAULT.get_or_init(|| Arc::new(Jieba::default())).clone(),
        "empty" => JIEBA_EMPTY.get_or_init(|| Arc::new(Jieba::empty())).clone(),
        _ => JIEBA_EMPTY.get_or_init(|| Arc::new(Jieba::empty())).clone(),
    }
}

