-- F18.3: o esquema de antes do padrão de migrações (bancos antigos só ganham a versão 1).
CREATE TABLE IF NOT EXISTS tasks (
                    id TEXT PRIMARY KEY,
                    status INTEGER NOT NULL DEFAULT 0,
                    lease_id TEXT,
                    lease_until TEXT,
                    attempts INTEGER NOT NULL DEFAULT 1,
                    payload TEXT NOT NULL DEFAULT '{}',
                    created_at TEXT NOT NULL,
                    updated_at TEXT NOT NULL
                );
                CREATE INDEX IF NOT EXISTS idx_tasks_status ON tasks(status);
                CREATE INDEX IF NOT EXISTS idx_tasks_lease_until ON tasks(lease_until);

                CREATE TABLE IF NOT EXISTS runs (
                    id TEXT PRIMARY KEY,
                    task_id TEXT NOT NULL REFERENCES tasks(id),
                    started_at TEXT NOT NULL,
                    status TEXT NOT NULL DEFAULT 'running',
                    finished_at TEXT
                );
                CREATE INDEX IF NOT EXISTS idx_runs_task_id ON runs(task_id);

                CREATE TABLE IF NOT EXISTS task_answers (
                    id INTEGER PRIMARY KEY AUTOINCREMENT,
                    task_id TEXT NOT NULL REFERENCES tasks(id),
                    question TEXT NOT NULL,
                    answer TEXT NOT NULL,
                    answered_at TEXT NOT NULL
                );
                CREATE INDEX IF NOT EXISTS idx_task_answers_task_id ON task_answers(task_id);

                CREATE TABLE IF NOT EXISTS run_events (
                    id INTEGER PRIMARY KEY AUTOINCREMENT,
                    run_id TEXT NOT NULL REFERENCES runs(id),
                    kind TEXT NOT NULL,
                    detail TEXT,
                    created_at TEXT NOT NULL
                );
