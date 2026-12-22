use crate::roster::TOOLS;
use crate::tools_db;
use rtools_core::util::{start_tool, usage};

pub fn run(tool: &str, eng: &str, out: &Option<String>, rest: &[String]) -> std::io::Result<()> {
    match tool {
        "db-pgaudit" => tools_db::pgaudit(eng, out, rest),
        "db-pgwire" => tools_db::pgwire(eng, out, rest),
        "db-mysqlaudit" => tools_db::mysqlaudit(eng, out, rest),
        "db-mysqlwire" => tools_db::mysqlwire(eng, out, rest),
        "db-mssqllink" => tools_db::mssqllink(eng, out, rest),
        "db-mssqllaudit" => tools_db::mssqllaudit(eng, out, rest),
        "db-oracleaudit" => tools_db::oracleaudit(eng, out, rest),
        "db-sqlbrute" => tools_db::sqlbrute(eng, out, rest),
        "db-privesccheck" => tools_db::privesccheck(eng, out, rest),
        "db-schemamap" => tools_db::schemamap(eng, out, rest),
        "db-plaudit" => tools_db::plaudit(eng, out, rest),
        "db-replicacheck" => tools_db::replicacheck(eng, out, rest),
        "db-sqlproxy" => tools_db::sqlproxy(eng, out, rest),
        "db-clickaudit" => tools_db::clickaudit(eng, out, rest),
        "db-sqlitefiles" => tools_db::sqlitefiles(eng, out, rest),
        "db-mongoaudit" => tools_db::mongoaudit(eng, out, rest),
        "db-mongowire" => tools_db::mongowire(eng, out, rest),
        "db-redisaudit" => tools_db::redisaudit(eng, out, rest),
        "db-redisdata" => tools_db::redisdata(eng, out, rest),
        "db-esaudit" => tools_db::esaudit(eng, out, rest),
        "db-esquery" => tools_db::esquery(eng, out, rest),
        "db-cassaudit" => tools_db::cassaudit(eng, out, rest),
        "db-memcacheaudit" => tools_db::memcacheaudit(eng, out, rest),
        "db-couchaudit" => tools_db::couchaudit(eng, out, rest),
        "db-neo4jaudit" => tools_db::neo4jaudit(eng, out, rest),
        "db-queueaudit" => tools_db::queueaudit(eng, out, rest),
        "db-influx-timescale" => tools_db::influx_timescale(eng, out, rest),
        "db-sqli-core" => tools_db::sqli_core(eng, out, rest),
        "db-sqli-extract" => tools_db::sqli_extract(eng, out, rest),
        "db-sqli-blind" => tools_db::sqli_blind(eng, out, rest),
        "db-sqli-oob" => tools_db::sqli_oob(eng, out, rest),
        "db-secondorder" => tools_db::secondorder(eng, out, rest),
        "db-orm-inj" => tools_db::orm_inj(eng, out, rest),
        "db-nosqli" => tools_db::nosqli(eng, out, rest),
        "db-header-sqli" => tools_db::header_sqli(eng, out, rest),
        "db-sqli-waf" => tools_db::sqli_waf(eng, out, rest),
        "db-sqlmap-report" => tools_db::sqlmap_report(eng, out, rest),
        "db-backuphunt" => tools_db::backuphunt(eng, out, rest),
        "db-binlogparse" => tools_db::binlogparse(eng, out, rest),
        "db-mdf-carve" => tools_db::mdf_carve(eng, out, rest),
        "db-ibd-carve" => tools_db::ibd_carve(eng, out, rest),
        "db-logleak" => tools_db::logleak(eng, out, rest),
        "db-snapshotcheck" => tools_db::snapshotcheck(eng, out, rest),
        "db-tdeaudit" => tools_db::tdeaudit(eng, out, rest),
        "db-exfil-paths" => tools_db::exfil_paths(eng, out, rest),
        _ => {
            let mut w = start_tool(out, tool, eng)?;
            let entry = TOOLS.iter().find(|(id, _, _)| *id == tool);
            let hint = entry.map(|(_, p, _)| p.to_string()).unwrap_or_else(|| "(unknown id; run `db list`)".into());
            usage(&mut w, tool, &hint)
        }
    }
}
