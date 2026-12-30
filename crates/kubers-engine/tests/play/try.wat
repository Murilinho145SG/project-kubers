;; A mod that does something for every kind of thing that it is told. It counts how
;; often its block is used, and keeps that with the world.
(module
  (import "kubers" "announce_" (func $announce (param i32 i32) (result i32)))
  (import "kubers" "answer_" (func $answer (param i32 i32) (result i32)))
  (import "kubers" "set_look_" (func $set_look (param i32 i32) (result i32)))
  (import "kubers" "wake_after_" (func $wake_after (param i32 i32) (result i32)))
  (import "kubers" "break_block_" (func $break_block (param i32 i32) (result i32)))
  (import "kubers" "drop_item_" (func $drop_item (param i32 i32) (result i32)))
  (import "kubers" "offer_item_" (func $offer_item (param i32 i32) (result i32)))
  (import "kubers" "request_item_" (func $request_item (param i32 i32) (result i32)))
  (memory (export "memory") 1)
  (global $count (mut i32) (i32.const 0))

  ;; Texts, each with its length in front.
  (data (i32.const 0) "\06\00\00\00used 0")
  (data (i32.const 32) "\05\00\00\00timer")
  (data (i32.const 64) "\04\00\00\00gone")
  ;; A look, with room for a place in front, and one with ticks behind.
  (data (i32.const 96) "............\03\00\00\00lit")
  (data (i32.const 128) "............\28\00\00\00")
  ;; That a block leaves something, and forty stones, both at a place too.
  (data (i32.const 160) "............\01\00\00\00")
  (data (i32.const 192) "............\0f\00\00\00minecraft:stone\28\00\00\00")

  ;; Forty stones and fifty of them for what is at a place, by its first side.
  (data (i32.const 256) "............\00\00\00\00\0f\00\00\00minecraft:stone\28\00\00\00")
  (data (i32.const 320) "............\00\00\00\00\0f\00\00\00minecraft:stone\32\00\00\00")

  (func (export "kubers_revision") (result i32) (i32.const 3))
  (func (export "kubers_start"))
  (func (export "kubers_buffer") (param i32) (result i32) (i32.const 4096))
  (func (export "kubers_save") (result i32)
    (i32.store (i32.const 4096) (global.get $count))
    (i32.const 4))
  (func (export "kubers_load")
    (global.set $count (i32.load (i32.const 4096))))

  (func $used
    (global.set $count (i32.add (global.get $count) (i32.const 1)))
    (i32.store8 (i32.const 9) (i32.add (i32.const 48) (global.get $count)))
    (drop (call $announce (i32.const 0) (i32.const 10)))
    ;; The place stands behind the block's name, which is "try:box".
    (memory.copy (i32.const 96) (i32.const 4107) (i32.const 12))
    (memory.copy (i32.const 128) (i32.const 4107) (i32.const 12))
    (memory.copy (i32.const 160) (i32.const 4107) (i32.const 12))
    (memory.copy (i32.const 192) (i32.const 4107) (i32.const 12))
    ;; And the place beside it.
    (memory.copy (i32.const 256) (i32.const 4107) (i32.const 12))
    (i32.store (i32.const 256) (i32.add (i32.load (i32.const 256)) (i32.const 1)))
    (memory.copy (i32.const 320) (i32.const 256) (i32.const 12))
    (drop (call $set_look (i32.const 96) (i32.const 19)))
    (drop (call $wake_after (i32.const 128) (i32.const 16))))

  (func (export "kubers_tell") (param $kind i32) (result i32)
    (local $first i32)
    ;; The first letter of the first text.
    (local.set $first (i32.load8_u (i32.const 4100)))
    (if (i32.eq (local.get $kind) (i32.const 1))
      (then (call $used) (return (i32.const 1))))
    (if (i32.eq (local.get $kind) (i32.const 4))
      (then (drop (call $announce (i32.const 32) (i32.const 9)))))
    (if (i32.eq (local.get $kind) (i32.const 28))
      (then (drop (call $announce (i32.const 64) (i32.const 8)))))
    ;; Its commands are "fail", "spin", "break", which breaks the last block, and
    ;; "put" and "take", which are about what is beside it.
    (if (i32.eq (local.get $kind) (i32.const 9))
      (then
        (if (i32.eq (local.get $first) (i32.const 102)) (then unreachable))
        (if (i32.eq (local.get $first) (i32.const 98))
          (then
            (drop (call $break_block (i32.const 160) (i32.const 16)))
            (drop (call $drop_item (i32.const 192) (i32.const 35)))
            (return (i32.const 1))))
        (if (i32.eq (local.get $first) (i32.const 112))
          (then
            (drop (call $offer_item (i32.const 256) (i32.const 39)))
            (return (i32.const 1))))
        (if (i32.eq (local.get $first) (i32.const 116))
          (then
            (drop (call $request_item (i32.const 320) (i32.const 39)))
            (return (i32.const 1))))
        (loop $forever (br $forever))))
    ;; Nobody may break bedrock, the only block with a name as long as that.
    (if (i32.eq (local.get $kind) (i32.const 21))
      (then (return (i32.eq (i32.load (i32.const 4096)) (i32.const 17)))))
    ;; What begins with an x is not heard, and all else with another letter.
    (if (i32.eq (local.get $kind) (i32.const 26))
      (then
        (if (i32.ne (local.get $first) (i32.const 120))
          (then
            (i32.store8 (i32.const 4100) (i32.const 33))
            (drop (call $answer
              (i32.const 4096)
              (i32.add (i32.const 4) (i32.load (i32.const 4096)))))))
        (return (i32.const 1))))
    (i32.const 0)))
