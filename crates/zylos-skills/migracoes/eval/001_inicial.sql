-- F18.3: o esquema de antes do padrão de migrações (bancos antigos só ganham a versão 1).
CREATE TABLE IF NOT EXISTS eval_runs (
                run_id TEXT PRIMARY KEY,
                test_case_id TEXT NOT NULL,
                skill_name TEXT NOT NULL,
                judge_provider TEXT NOT NULL,
                overall_score REAL NOT NULL,
                verdict TEXT NOT NULL,
                evaluated_at TEXT NOT NULL,
                total_duration_ms REAL NOT NULL,
                report_json TEXT NOT NULL,
                tags TEXT NOT NULL DEFAULT ''
            );
            CREATE INDEX IF NOT EXISTS idx_eval_runs_skill ON eval_runs(skill_name);
            CREATE INDEX IF NOT EXISTS idx_eval_runs_date ON eval_runs(evaluated_at);
            CREATE INDEX IF NOT EXISTS idx_eval_runs_provider ON eval_runs(judge_provider);
            CREATE TABLE IF NOT EXISTS benchmark_data (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                skill_name TEXT NOT NULL,
                latency_json TEXT NOT NULL,
                measured_at TEXT NOT NULL
            );
            CREATE INDEX IF NOT EXISTS idx_bench_skill ON benchmark_data(skill_name);
