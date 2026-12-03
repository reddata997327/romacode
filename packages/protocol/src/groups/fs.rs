//! Rust counterpart of the TypeScript module `romacode/packages/protocol/src/groups/fs.rs`.
//!
//! Original imports:
//!   import { FileSystem } from "@romacode/schema/filesystem"
//!   import { Location } from "@romacode/schema/location"
//!   import { PositiveInt } from "@romacode/schema/schema"
//!   import { Schema } from "effect"
//!   import { HttpApiEndpoint, HttpApiGroup, HttpApiSchema, OpenApi } from "effect/http-api"
//!   import { FileNotFoundError, ServiceUnavailableError } from "../errors.js"
//!   import { LocationQuery, locationQueryOpenApi } from "./location.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

/// `LocationQuery.fields` stand-in.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct LocationQuery {
    pub directory: String,
    pub workspaceID: Option<String>,
}

/// `FileSystem.FindInput.fields` stand-in.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct FindInput {
    pub query: String,
    /// "file" | "directory".
    pub r#type: Option<String>,
}

/// `ListQuery`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ListQuery {
    pub directory: String,
    pub workspaceID: Option<String>,
    /// An absolute path or a path relative to the requested location.
    /// Defaults to the location directory.
    pub path: Option<String>,
}

/// `WriteQuery`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct WriteQuery {
    pub directory: String,
    pub workspaceID: Option<String>,
    /// An absolute path or a path relative to the requested location.
    /// Missing parent directories are created.
    pub path: String,
}

/// `WatchPayload`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct WatchPayload {
    /// A file path relative to the requested location.
    pub path: String,
}

/// `FindQuery`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct FindQuery {
    pub directory: String,
    pub workspaceID: Option<String>,
    pub query: String,
    pub r#type: Option<String>,
    /// `PositiveInt`, parsed from a string on the wire.
    pub limit: Option<u32>,
}

/// `FileSystem.Entry` stand-in.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct FileSystemEntry {
    pub path: String,
    /// "file" | "directory".
    pub r#type: String,
}

/// `FileSystem.Write` stand-in: the resolved absolute path of the write.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct FileSystemWrite {
    pub path: String,
}

/// One HTTP endpoint inside a group (shared shape with the api.rs mirror).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Endpoint {
    pub id: String,
    pub method: String,
    pub path: String,
    pub summary: String,
    pub description: String,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct ApiGroup {
    pub id: String,
    pub title: String,
    pub description: String,
    pub endpoints: Vec<Endpoint>,
}

/// `FileSystemGroup` - `server.fs`: experimental location-scoped filesystem routes.
///
/// Endpoints:
/// - `fs.read` - `GET /api/fs/read/*`: stream one file relative to the
///   requested location with ETag, Last-Modified, and single-range HTTP
///   Range support (206 Partial Content, 416 Range Not Satisfiable, and
///   304 Not Modified; multi-range and malformed Range headers fall back to 200).
/// - `fs.list` - `GET /api/fs/list`: list direct children using an absolute
///   path or a path relative to the requested location, including parents
///   and siblings outside its directory. Entry paths remain relative to the
///   requested location; listing does not switch locations.
/// - `fs.find` - `GET /api/fs/find`: find recursively ranked filesystem
///   entries relative to the requested location.
/// - `fs.write` - `POST /api/experimental/fs/write`: write the raw request
///   body to an absolute path or a path relative to the requested location,
///   creating parent directories, and return the resolved absolute path.
///   Unlike read, the target is not confined to the location.
/// - `fs.watch` - `POST /api/experimental/fs/watch`: watch one file relative
///   to the requested location for 24 hours, publishing filesystem.changed
///   on that location when it changes. Watching an already watched file
///   resets its expiry. Paths follow read confinement.
/// - `fs.unwatch` - `DELETE /api/experimental/fs/watch`: stop watching one
///   file relative to the requested location.
pub fn FileSystemGroup() -> ApiGroup {
    ApiGroup {
        id: "server.fs".to_string(),
        title: "filesystem".to_string(),
        description: "Experimental location-scoped filesystem routes.".to_string(),
        endpoints: vec![
            Endpoint {
                id: "fs.read".to_string(),
                method: "GET".to_string(),
                path: "/api/fs/read/*".to_string(),
                summary: "Read file".to_string(),
                description: "Stream one file relative to the requested location with ETag, Last-Modified, and single-range HTTP Range support (206 Partial Content, 416 Range Not Satisfiable, and 304 Not Modified; multi-range and malformed Range headers fall back to 200).".to_string(),
            },
            Endpoint {
                id: "fs.list".to_string(),
                method: "GET".to_string(),
                path: "/api/fs/list".to_string(),
                summary: "List directory".to_string(),
                description: "List direct children using an absolute path or a path relative to the requested location, including parents and siblings outside its directory. Entry paths remain relative to the requested location; listing does not switch locations.".to_string(),
            },
            Endpoint {
                id: "fs.find".to_string(),
                method: "GET".to_string(),
                path: "/api/fs/find".to_string(),
                summary: "Find files".to_string(),
                description: "Find recursively ranked filesystem entries relative to the requested location.".to_string(),
            },
            Endpoint {
                id: "experimental.fs.write".to_string(),
                method: "POST".to_string(),
                path: "/api/experimental/fs/write".to_string(),
                summary: "Write file".to_string(),
                description: "Write the raw request body to an absolute path or a path relative to the requested location, creating parent directories, and return the resolved absolute path. Unlike read, the target is not confined to the location. Experimental: may change without compatibility guarantees.".to_string(),
            },
            Endpoint {
                id: "experimental.fs.watch".to_string(),
                method: "POST".to_string(),
                path: "/api/experimental/fs/watch".to_string(),
                summary: "Watch file".to_string(),
                description: "Watch one file relative to the requested location for 24 hours, publishing filesystem.changed on that location when it changes. Watching an already watched file resets its expiry. Paths follow read confinement. Experimental: may change without compatibility guarantees.".to_string(),
            },
            Endpoint {
                id: "experimental.fs.unwatch".to_string(),
                method: "DELETE".to_string(),
                path: "/api/experimental/fs/watch".to_string(),
                summary: "Unwatch file".to_string(),
                description: "Stop watching one file relative to the requested location. Experimental: may change without compatibility guarantees.".to_string(),
            },
        ],
    }
}
