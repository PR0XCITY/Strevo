CREATE INDEX change_row ON change (table_name, row_id);
CREATE INDEX change_device ON change (device, hlc);
UPDATE change SET json = json_set(json, '$.parts', (SELECT parts FROM log WHERE log.updated = change.hlc))
 WHERE table_name = 'log' AND hlc IN (SELECT updated FROM log);
ALTER TABLE peer ADD COLUMN address TEXT;
ALTER TABLE peer ADD COLUMN synced TEXT;
