;; Hellforge engine -- hand-written WebAssembly text. GPLv2 (derived from the behavior description of
;; id Software's GPL DOOM 1.9 engine). See docs/LAYOUT.md for memory layout and module contract.
(module
  (import "env" "log" (func $js_log (param i32 i32)))
  (import "env" "fatal" (func $js_fatal (param i32 i32)))
  (import "env" "file_read" (func $js_file_read (param i32 i32 i32) (result i32)))
  (import "env" "file_write" (func $js_file_write (param i32 i32 i32) (result i32)))
  (memory (export "memory") 1024)
