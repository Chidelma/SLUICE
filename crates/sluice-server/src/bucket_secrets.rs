pub trait BucketSecrets: Send + Sync {
    fn save(&self, id: &str, secret: &str) -> Result<(), String>;

    fn load(&self, id: &str) -> Result<Option<String>, String>;

    fn delete(&self, id: &str) -> Result<(), String>;
}
