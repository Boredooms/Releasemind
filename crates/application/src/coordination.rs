use redis::aio::ConnectionManager;
use redis::{AsyncCommands, Script};
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Debug, thiserror::Error)]
pub enum CoordinationError {
    #[error("redis url is invalid")]
    InvalidUrl,
    #[error("redis unavailable")]
    Unavailable,
}

impl From<redis::RedisError> for CoordinationError {
    fn from(e: redis::RedisError) -> Self {
        tracing::warn!(kind = ?e.kind(), "redis error");
        Self::Unavailable
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RateDecision {
    pub allowed: bool,
    pub remaining: u32,
    /// Seconds until the current window resets; sent as `Retry-After` when denied.
    pub retry_after_secs: u64,
}

/// Redis-backed coordination. Cloning shares one multiplexed connection.
#[derive(Clone)]
pub struct Coordination {
    conn: ConnectionManager,
    namespace: String,
}

impl std::fmt::Debug for Coordination {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Coordination")
            .field("namespace", &self.namespace)
            .finish()
    }
}

impl Coordination {
    /// `url` is `redis://` locally and `rediss://` (TLS) for hosted Redis. It is never logged.
    pub async fn connect(url: &str, namespace: &str) -> Result<Self, CoordinationError> {
        let client = redis::Client::open(url).map_err(|_| CoordinationError::InvalidUrl)?;
        let conn = ConnectionManager::new(client).await?;
        Ok(Self {
            conn,
            namespace: namespace.to_string(),
        })
    }

    fn key(&self, k: &str) -> String {
        format!("{}:{}", self.namespace, k)
    }

    pub async fn ping(&self) -> Result<(), CoordinationError> {
        let mut c = self.conn.clone();
        let pong: String = redis::cmd("PING").query_async(&mut c).await?;
        if pong == "PONG" {
            Ok(())
        } else {
            Err(CoordinationError::Unavailable)
        }
    }

    /// Fixed-window counter: at most `limit` calls per `window_secs` per `key`.
    pub async fn rate_limit(
        &self,
        key: &str,
        limit: u32,
        window_secs: u64,
    ) -> Result<RateDecision, CoordinationError> {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        let bucket = now / window_secs;
        let k = self.key(&format!("rl:{key}:{bucket}"));
        let mut c = self.conn.clone();
        let count: u32 = c.incr(&k, 1u32).await?;
        if count == 1 {
            let _: () = c.expire(&k, window_secs as i64 + 1).await?;
        }
        let retry_after_secs = window_secs - (now % window_secs);
        Ok(RateDecision {
            allowed: count <= limit,
            remaining: limit.saturating_sub(count),
            retry_after_secs,
        })
    }

    /// `SET key owner NX PX ttl`. Returns true when this owner now holds the lock.
    pub async fn try_lock(
        &self,
        name: &str,
        owner: &str,
        ttl_ms: u64,
    ) -> Result<bool, CoordinationError> {
        let mut c = self.conn.clone();
        let set: Option<String> = redis::cmd("SET")
            .arg(self.key(&format!("lock:{name}")))
            .arg(owner)
            .arg("NX")
            .arg("PX")
            .arg(ttl_ms)
            .query_async(&mut c)
            .await?;
        Ok(set.is_some())
    }

    /// Releases the lock only if `owner` still holds it (compare-and-delete).
    pub async fn unlock(&self, name: &str, owner: &str) -> Result<bool, CoordinationError> {
        let mut c = self.conn.clone();
        let script = Script::new("if redis.call('get', KEYS[1]) == ARGV[1] then return redis.call('del', KEYS[1]) else return 0 end");
        let n: i32 = script
            .key(self.key(&format!("lock:{name}")))
            .arg(owner)
            .invoke_async(&mut c)
            .await?;
        Ok(n == 1)
    }

    /// Extends a held lock (leader renewal). False when the lock was lost.
    pub async fn renew(
        &self,
        name: &str,
        owner: &str,
        ttl_ms: u64,
    ) -> Result<bool, CoordinationError> {
        let mut c = self.conn.clone();
        let script = Script::new("if redis.call('get', KEYS[1]) == ARGV[1] then return redis.call('pexpire', KEYS[1], ARGV[2]) else return 0 end");
        let n: i32 = script
            .key(self.key(&format!("lock:{name}")))
            .arg(owner)
            .arg(ttl_ms)
            .invoke_async(&mut c)
            .await?;
        Ok(n == 1)
    }
}
