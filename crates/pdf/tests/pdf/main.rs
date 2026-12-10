//! The PDF crate through PDFium: reading label pages into copies, the page logos, the chain from
//! pages to a saved batch, copying pages and the worker thread. One test binary, so the shared
//! helpers are each used somewhere.

mod common;
mod copies;
mod logos;
mod pipeline;
mod worker;
mod write;
