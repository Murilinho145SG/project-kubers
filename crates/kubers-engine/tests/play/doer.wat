;; Does what its commands say: "boom" explodes, with the power that is written as a
;; digit behind it, and "run" hands its words to the game, those between two ";" at a
;; time, and says what went wrong with each, or that all is well.
(module
  (import "kubers" "announce_" (func $announce (param i32 i32) (result i32)))
  (import "kubers" "reply" (func $reply (param i32)))
  (import "kubers" "explode_" (func $explode (param i32 i32) (result i32)))
  (import "kubers" "command_" (func $command (param i32 i32) (result i32)))
  (memory (export "memory") 1)
  (data (i32.const 0) "\04\00\00\00done")
  ;; Right above the ground, at 3, -60 and 0, and how strong.
  (data (i32.const 32) "\03\00\00\00\c4\ff\ff\ff\00\00\00\00....")
  (func (export "kubers_revision") (result i32) (i32.const 3))
  (func (export "kubers_start"))
  (func (export "kubers_buffer") (param i32) (result i32) (i32.const 4096))
  (func (export "kubers_save") (result i32) (i32.const 0))
  (func (export "kubers_load"))
  (func (export "kubers_tell") (param $kind i32) (result i32)
    (local $words i32) (local $length i32) (local $end i32) (local $at i32)
    (if (i32.ne (local.get $kind) (i32.const 9)) (then (return (i32.const 0))))
    ;; Behind the name of the command.
    (local.set $words
      (i32.add (i32.const 4100) (i32.load (i32.const 4096))))
    (if (i32.eq (i32.load8_u (i32.const 4100)) (i32.const 98)) (then
      (f32.store (i32.const 44) (f32.convert_i32_u
        (i32.sub (i32.load8_u offset=4 (local.get $words)) (i32.const 48))))
      (drop (call $explode (i32.const 32) (i32.const 16)))
      (return (i32.const 1))))
    (local.set $end
      (i32.add (i32.add (local.get $words) (i32.const 4)) (i32.load (local.get $words))))
    (loop $each
      (local.set $at (i32.add (local.get $words) (i32.const 4)))
      (block $found
        (loop $letters
          (br_if $found (i32.ge_u (local.get $at) (local.get $end)))
          (br_if $found (i32.eq (i32.load8_u (local.get $at)) (i32.const 59)))
          (local.set $at (i32.add (local.get $at) (i32.const 1)))
          (br $letters)))
      ;; Its length goes over what has been done.
      (i32.store (local.get $words)
        (i32.sub (i32.sub (local.get $at) (local.get $words)) (i32.const 4)))
      (local.set $length (call $command
        (local.get $words)
        (i32.sub (local.get $at) (local.get $words))))
      (if (i32.lt_s (local.get $length) (i32.const 0))
        (then (drop (call $announce (i32.const 0) (i32.const 8))))
        (else
          (call $reply (i32.const 1028))
          (i32.store (i32.const 1024) (local.get $length))
          (drop (call $announce (i32.const 1024)
            (i32.add (i32.const 4) (local.get $length))))))
      (local.set $words (i32.sub (local.get $at) (i32.const 3)))
      (br_if $each (i32.lt_u (local.get $at) (local.get $end))))
    (i32.const 1)))
