# **Shardis**

###### A Redis protocol server in Rust that stores data in consistent hashed SQLite shards.

Shardis is a learning project. It's a small, simplified take on the idea from Blobasur Zerodha: speak the redis protocol on the front, store the data on SQLite on the back, and spread the key across shards with consistent hashing

---

###### Learning goals

- Network protocols : parse the redis wire protocol ( RESP )

- Async Rust : Tokio - TCP server task

- Web api's in RUST : axum

- Consistent hashing : Hash rings and virtual nodes ( Java )

- Embedded storage : SQLite, transaction, WAL mode, TTL cleanup

- System design : one storage core serving two protocols

---

###### Architecture

```
redis-cli ──RESP :6380──┐
                        ├──▶ Router (consistent hash ring) ──▶ shard-0.db
curl ──────HTTP :8080───┘                                  ├─▶ shard-1.db
                                                           └─▶ shard-2.db
```

- Resp server : Accept redis client

- Http server: Accept plain Http ( curl, browser )

- Router : Hashes each key on a consistent hash ring to pick a shard

- Shard actor : one tokio task per shard - it owns the SQLite connection and handles all reads and writes for that shard

- SQLite files : 3 plain DB files in data/ . SQLite is embeeded in the binary, so there is no DB server

---

## How a request flows

Example: `SET user:42 hello`

2. `redis-cli` sends RESP bytes: `*3\r\n$3\r\nSET\r\n$7\r\nuser:42\r\n$5\r\nhello\r\n`
4. The RESP server decodes them into a command: `SET user:42 hello`
6. The router hashes `user:42`, which maps to **shard 1**
8. The command is sent to shard 1's queue (a Tokio `mpsc` channel)
10. Shard 1 writes the row into `shard-1.db` and replies through a `oneshot` channel
12. The server sends `+OK\r\n` back to the client

The same key through HTTP takes the same path:

```bash
curl -X PUT localhost:8080/kv/user:42 -d 'hello'curl localhost:8080/kv/user:42          # → hello
```

---

## Storage

Each shard is one SQLite file with the same table:

sql

```sql
CREATE TABLE IF NOT EXISTS kv (  key        TEXT PRIMARY KEY,  value      BLOB NOT NULL,  expires_at INTEGER          -- unix seconds, NULL = never expires);CREATE INDEX IF NOT EXISTS idx_exp ON kv(expires_at);
```

Settings applied on open:

- `journal_mode = WAL`: reads don't block on writes
- `synchronous = NORMAL`: fast, and safe if the process crashes

**TTL / expiry:**

- Reads skip expired rows (`expires_at > now`)
- A background timer per shard deletes expired rows in small batches
