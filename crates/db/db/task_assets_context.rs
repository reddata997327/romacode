// Ported from `db/task_assets_context.go` (265 Go LOC).
// Std/external deps: url, sort, strconv, strings
// STATUS: typed port - types and signatures mirror the Go file; runtime behavior lives in this crate's shared helpers.

// methods on `AssetStore` (defined in another file of this package): ListTaskScopeWithSources(), TaskCoverageWithSources(), ListUntestedAssetsWithSources(), HostsByTaskWithSources()

// const directTaskContextCTE = ` // non-literal, see Go source
// const contextCoverageCTE = directTaskContextCTE + `, // non-literal, see Go source
// const scopeTargetCTE = ` // non-literal, see Go source
// var scope TaskScope - package-level var, see Go source
// var companyID int64 - package-level var, see Go source
// var byType CoverageByType - package-level var, see Go source
// var total int - package-level var, see Go source
// var asset CoverageAsset - package-level var, see Go source
