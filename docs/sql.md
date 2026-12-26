# SQL 读法

SQL 是和数据库说话的语言。一条语句通常做一件事：建结构、写入、查询、修改或删除。读 SQL 时，先看开头的动词，再看它作用在哪张表、哪些列、哪些行上。

本文按“能读懂常见语句”来写。例子用 SQLite 语法，多数写法在其他数据库里也通用。

## 数据库里有什么

| 名称   | 含义                                                                     |
| ------ | ------------------------------------------------------------------------ |
| 数据库 | 一组表，以及表上的索引、约束                                             |
| 表     | 一类数据。例如“标签”“计划”各是一张表                                     |
| 列     | 表的一个字段。例如名称、创建时间                                         |
| 行     | 表里的一条记录                                                           |
| 主键   | 能唯一标识一行的列，常见名字是 `id`                                      |
| 索引   | 按某一列建的查找目录，用来加快查询，有时也用来保证不重复                 |
| 约束   | 数据库强制执行的规则，例如不能为空、不能重复、必须指向另一张表里已有的行 |

表负责存数据。索引和约束负责怎么查、哪些值合法。

## 怎么读一条语句

SQL 关键字通常大写，表名和列名按项目自己的命名来。大小写在多数数据库里不区分关键字，但字符串内容区分大小写。

```sql
SELECT id, name
FROM tag
WHERE deleted_at IS NULL
ORDER BY updated_at DESC;
```

按顺序读：

1. `SELECT id, name`：要取出哪些列
2. `FROM tag`：从哪张表取
3. `WHERE deleted_at IS NULL`：只要满足条件的行
4. `ORDER BY updated_at DESC`：按更新时间从新到旧排
5. `;`：一条语句结束

`--` 后面到行尾是注释，给人看，数据库会忽略。

```sql
-- 未删除标签的名称唯一。
CREATE UNIQUE INDEX tag_name_alive ON tag(name) WHERE deleted_at IS NULL;
```

## 常见语句分成两类

| 类别     | 作用               | 常见动词                               |
| -------- | ------------------ | -------------------------------------- |
| 定义结构 | 建表、改表、建索引 | `CREATE`、`ALTER`、`DROP`              |
| 操作数据 | 增删改查           | `INSERT`、`SELECT`、`UPDATE`、`DELETE` |

迁移脚本里大多是定义结构。业务代码里大多是操作数据。

## 数据类型

建表时要给每列指定类型。SQLite 常用这几种：

| 类型      | 存什么                            | 例子                             |
| --------- | --------------------------------- | -------------------------------- |
| `TEXT`    | 文本                              | 名称、UUID、JSON 字符串          |
| `INTEGER` | 整数                              | 时间戳、排序号、`0` / `1` 布尔值 |
| `REAL`    | 小数                              | 价格、比例                       |
| `BLOB`    | 原始字节                          | 少见，文件内容有时会这样存       |
| 不写类型  | SQLite 允许，其他数据库通常不允许 | 读旧脚本时可能遇到               |

`NULL` 表示“没有值”，和空字符串 `''`、数字 `0` 都不同。判断空值要写 `IS NULL` 或 `IS NOT NULL`，不要写 `= NULL`。

## 建表 `CREATE TABLE`

```sql
CREATE TABLE tag (
  id TEXT PRIMARY KEY NOT NULL,
  name TEXT NOT NULL,
  created_at INTEGER NOT NULL,
  updated_at INTEGER NOT NULL,
  deleted_at INTEGER
);
```

读法：新建一张叫 `tag` 的表，里面有五列。每一行是“列名 类型 约束”。

常见列约束：

| 写法                | 含义                                       |
| ------------------- | ------------------------------------------ |
| `NOT NULL`          | 这一列必须有值                             |
| `PRIMARY KEY`       | 主键。这一列能唯一标识一行                 |
| `UNIQUE`            | 这一列的值不能重复                         |
| `DEFAULT 值`        | 插入时如果没写这一列，就填这个默认值       |
| `REFERENCES 表(列)` | 外键。这一列必须指向另一张表里已经存在的值 |

没有写 `NOT NULL` 的列可以为空。上面的 `deleted_at INTEGER` 就可以是 `NULL`。

### 默认值

```sql
body TEXT NOT NULL DEFAULT '',
sort INTEGER NOT NULL DEFAULT 0,
status TEXT NOT NULL DEFAULT 'draft'
```

插入时省略这些列，数据库会填 `''`、`0`、`'draft'`。

### 复合主键

```sql
CREATE TABLE tag_ref (
  tag_id TEXT NOT NULL,
  owner TEXT NOT NULL,
  owner_id TEXT NOT NULL,
  PRIMARY KEY (tag_id, owner, owner_id)
);
```

主键写在表一级，表示这三列合在一起才唯一。单独看 `tag_id` 可以重复；同一组 `(tag_id, owner, owner_id)` 只能出现一次。

### 检查约束 `CHECK`

```sql
CHECK (status IN ('draft', 'scheduled', 'done')),
CHECK (interval >= 1)
```

插入或更新时，这一行必须让 `CHECK` 里的条件成立。`status` 只能是列出的三个值之一，`interval` 必须大于等于 1。

### 外键

```sql
plan_id TEXT NOT NULL REFERENCES plan(id) ON DELETE CASCADE
group_id TEXT REFERENCES plan_group(id) ON DELETE SET NULL
```

`REFERENCES plan(id)` 表示 `plan_id` 必须等于某条计划的 `id`。指向一个不存在的 `id` 时，插入或更新会失败。

`ON DELETE` 规定：被指向的那一行被删掉之后，当前行怎么办。

| 写法                          | 被指向的行删除后           |
| ----------------------------- | -------------------------- |
| 不写，或 `ON DELETE RESTRICT` | 如果还有行指向它，删除失败 |
| `ON DELETE CASCADE`           | 指向它的行一起删掉         |
| `ON DELETE SET NULL`          | 指向它的列改成 `NULL`      |

SQLite 默认不检查外键。连接上需要执行 `PRAGMA foreign_keys = ON;`，这些规则才会生效。

## 改表和删表

```sql
ALTER TABLE tag ADD COLUMN color TEXT NOT NULL DEFAULT '';
DROP TABLE tag;
DROP INDEX tag_updated_at;
```

`ALTER TABLE` 修改已有表。`DROP` 删除表或索引，数据或目录会一起去掉。迁移脚本里更常见的是 `CREATE`；已经上线的库很少直接 `DROP`。

`CREATE TABLE IF NOT EXISTS` 表示：表还不存在才创建，已经存在就跳过。

## 索引 `CREATE INDEX`

索引是另建的一份目录：按某个列排好序，并记下对应哪一行。按这列查询、排序时，数据库可以先翻目录，再定位到行。没有索引时，往往要从第一行扫到最后一行。

索引名只是目录自己的名字。查询语句写表名和列名即可，不必写出索引名。数据库会自己决定用不用某份索引。

主键和列上的 `UNIQUE` 会自动带一份唯一索引。所以按 `id` 查一行通常已经很快。

### 普通索引

```sql
CREATE INDEX tag_updated_at ON tag(updated_at);
```

拆开读：

- `CREATE INDEX`：建普通索引
- `tag_updated_at`：索引名
- `ON tag(updated_at)`：给 `tag` 表的 `updated_at` 列建目录

普通索引加快查找和排序。两行可以有相同的 `updated_at`。

### 唯一索引

```sql
CREATE UNIQUE INDEX tag_name ON tag(name);
```

`UNIQUE` 表示这份目录里，`name` 不能重复。插入或改名时如果撞名，数据库会报错。唯一索引同时做两件事：按该列查找更快，并且保证值不重复。

列定义里的 `name TEXT NOT NULL UNIQUE` 和单独写 `CREATE UNIQUE INDEX` 是同一类规则。差别在于：后者可以另起名字，也可以再加下面的 `WHERE`。

### 部分索引

```sql
CREATE UNIQUE INDEX tag_name_alive ON tag(name) WHERE deleted_at IS NULL;
CREATE INDEX tag_alive_updated ON tag(updated_at) WHERE deleted_at IS NULL;
```

末尾的 `WHERE` 表示只把满足条件的行放进目录，这种叫部分索引。

一种常见用法是软删：删除时只给 `deleted_at` 填上时间，行还留在表里。如果名称对全表唯一，已经删掉的名字会一直占着。加上 `WHERE deleted_at IS NULL` 之后，唯一规则只作用于未删除的行。删掉“工作”之后，可以再新建一个叫“工作”的标签。

### 多列索引

```sql
CREATE INDEX tag_ref_owner ON tag_ref(owner, owner_id);
CREATE INDEX plan_step_plan ON plan_step(plan_id, sort);
```

括号里有多列时，目录先按第一列排，第一列相同再按第二列排。

- `WHERE owner = 'plan' AND owner_id = '...'` 适合用 `(owner, owner_id)`
- `WHERE plan_id = '...' ORDER BY sort` 适合用 `(plan_id, sort)`

多列索引对“从左到右连续用到的列”最有效。只查第二列、不查第一列时，这份目录通常帮不上忙。

### 索引语法骨架

```sql
CREATE INDEX 索引名 ON 表名(列名);
CREATE UNIQUE INDEX 索引名 ON 表名(列名);
CREATE INDEX 索引名 ON 表名(列名) WHERE 条件;
CREATE UNIQUE INDEX 索引名 ON 表名(列名) WHERE 条件;
CREATE INDEX 索引名 ON 表名(列1, 列2);
```

## 插入 `INSERT`

```sql
INSERT INTO tag (id, name, created_at, updated_at)
VALUES ('a1', '工作', 1710000000000, 1710000000000);
```

向 `tag` 表插入一行，括号里的列和 `VALUES` 里的值按位置对应。没写到的列：有默认值就用默认值，允许为空就填 `NULL`，否则插入失败。

一次插入多行：

```sql
INSERT INTO tag (id, name, created_at, updated_at)
VALUES
  ('a1', '工作', 1710000000000, 1710000000000),
  ('a2', '生活', 1710000000000, 1710000000000);
```

业务代码里常见 `?` 或 `?1`、`?2`，这是占位符。真正的值由程序随后绑定，避免把用户输入直接拼进 SQL。

```sql
INSERT INTO tag (id, name, created_at, updated_at)
VALUES (?1, ?2, ?3, ?3);
```

## 查询 `SELECT`

```sql
SELECT id, name, updated_at
FROM tag
WHERE deleted_at IS NULL
ORDER BY updated_at DESC
LIMIT 20;
```

| 子句       | 作用                                  |
| ---------- | ------------------------------------- |
| `SELECT`   | 要哪些列。`SELECT *` 表示全部列       |
| `FROM`     | 从哪张表取                            |
| `WHERE`    | 筛选行                                |
| `ORDER BY` | 排序。`ASC` 升序，可省略；`DESC` 降序 |
| `LIMIT`    | 最多返回多少行                        |

`SELECT 1 FROM tag WHERE id = ?1` 不关心具体列，只关心有没有这样一行。程序常用它判断记录是否存在。

### `WHERE` 里常见条件

| 写法                            | 含义                                         |
| ------------------------------- | -------------------------------------------- |
| `=`、`!=`、`<`、`>`、`<=`、`>=` | 比较                                         |
| `AND`、`OR`                     | 并且、或者                                   |
| `IN ('draft', 'done')`          | 值属于这个列表                               |
| `BETWEEN 1 AND 10`              | 落在闭区间内                                 |
| `LIKE '工%'`                    | 文本匹配。`%` 表示任意一段，`_` 表示一个字符 |
| `IS NULL`、`IS NOT NULL`        | 为空、不为空                                 |
| `NOT`                           | 条件取反                                     |

`AND` 比 `OR` 优先。条件复杂时用括号把意图写清楚：

```sql
WHERE deleted_at IS NULL
  AND (status = 'draft' OR status = 'scheduled')
```

### 去重、计数、聚合

```sql
SELECT DISTINCT owner FROM tag_ref;
SELECT COUNT(*) FROM tag WHERE deleted_at IS NULL;
SELECT owner, COUNT(*) FROM tag_ref GROUP BY owner;
```

- `DISTINCT`：相同结果只留一份
- `COUNT(*)`：数行数
- `GROUP BY`：按某列分组后再统计
- `HAVING`：对分组后的结果再筛选，作用类似 `WHERE`，但用在聚合之后

其他常见聚合函数还有 `SUM`、`AVG`、`MIN`、`MAX`。

## 更新 `UPDATE`

```sql
UPDATE tag
SET name = '工作笔记', updated_at = 1710000001000
WHERE id = 'a1' AND deleted_at IS NULL;
```

`SET` 写出要改的列。`WHERE` 限定改哪些行。漏写 `WHERE` 会更新整张表，读语句时要特别看有没有筛选条件。

## 删除 `DELETE`

```sql
DELETE FROM tag_ref
WHERE owner = 'plan' AND owner_id = 'p1';
```

删除满足条件的行。漏写 `WHERE` 会清空整张表。

软删通常写成更新，而不是 `DELETE`：

```sql
UPDATE tag
SET deleted_at = 1710000001000, updated_at = 1710000001000
WHERE id = 'a1' AND deleted_at IS NULL;
```

行还在，只是带上了删除时间。之后的查询加上 `deleted_at IS NULL`，这些行就不会再出现。

## 多表查询 `JOIN`

一张表存一类数据。标签本身在 `tag`，标签挂到哪条记录上在 `tag_ref`。要把名称查出来，需要把两张表连起来。

```sql
SELECT tag.id, tag.name
FROM tag_ref
JOIN tag ON tag.id = tag_ref.tag_id
WHERE tag_ref.owner = 'plan'
  AND tag_ref.owner_id = 'p1'
  AND tag.deleted_at IS NULL;
```

`JOIN ... ON ...` 表示按什么条件把两行配成一对。这里是“引用里的 `tag_id` 等于标签表的 `id`”。

| 写法                   | 含义                                            |
| ---------------------- | ----------------------------------------------- |
| `JOIN` 或 `INNER JOIN` | 两边都能配上的行才留下                          |
| `LEFT JOIN`            | 左边的行都留下；右边配不上时，右边的列填 `NULL` |

列名在多张表里可能重复，所以写成 `表名.列名`。也可以给表起短别名：

```sql
SELECT t.id, t.name
FROM tag_ref AS r
JOIN tag AS t ON t.id = r.tag_id
WHERE r.owner = 'plan' AND r.owner_id = 'p1';
```

`AS` 可以省略，写成 `FROM tag_ref r`。

## 事务

事务把多条语句绑成一组：要么全部成功，要么全部撤销。

```sql
BEGIN;
UPDATE plan SET deleted_at = 1710000001000 WHERE id = 'p1';
DELETE FROM plan_step WHERE plan_id = 'p1';
DELETE FROM plan_comment WHERE plan_id = 'p1';
COMMIT;
```

`COMMIT` 提交。中途失败时用 `ROLLBACK` 撤销，数据库回到 `BEGIN` 之前的样子。读到业务代码里的“在一个事务里执行”，意思就是这几步要一起成功。

## 读语句时的顺序

拿到一条陌生 SQL，可以按这个顺序看：

1. 开头动词是 `CREATE`、`SELECT`、`INSERT`、`UPDATE` 还是 `DELETE`
2. 作用在哪张表
3. 涉及哪些列
4. `WHERE` 限定了哪些行
5. 有没有 `ORDER BY`、`GROUP BY`、`JOIN`、`LIMIT`
6. 如果是建表或建索引，再看约束：主键、唯一、外键、`CHECK`、部分索引的 `WHERE`

例如：

```sql
CREATE UNIQUE INDEX plan_group_name ON plan_group(name) WHERE deleted_at IS NULL;
```

读出来就是：给 `plan_group` 表建一份唯一索引，按 `name` 排列，只收录 `deleted_at` 为空的行。效果是未删除清单的名称不能重复。

再例如：

```sql
SELECT id, name FROM plan_group
WHERE deleted_at IS NULL
ORDER BY sort, created_at;
```

读出来就是：从未删除的清单里取出 `id` 和 `name`，先按 `sort` 排，`sort` 相同再按 `created_at` 排。
