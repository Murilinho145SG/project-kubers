;; Says the number of each thing that it is told of creatures, has all blows do two
;; half hearts, and takes away what is near when it is told so.
(module
  (import "kubers" "announce_" (func $announce (param i32 i32) (result i32)))
  (import "kubers" "answer_" (func $answer (param i32 i32) (result i32)))
  (import "kubers" "reply" (func $reply (param i32)))
  (import "kubers" "mobs_near_" (func $near (param i32 i32) (result i32)))
  (import "kubers" "remove_mob_" (func $remove (param i32 i32) (result i32)))
  (import "kubers" "name_mob_" (func $name (param i32 i32) (result i32)))
  (memory (export "memory") 1)
  (data (i32.const 0) "\08\00\00\00event 00")
  (data (i32.const 32) "\00\00\00\40")
  ;; Within 64 blocks of the middle, and of any kind.
  (data (i32.const 48) "\00\00\00\00\c4\ff\ff\ff\00\00\00\00\00\00\80\42\00\00\00\00")
  (data (i32.const 528) "\03\00\00\00Bob")
  (func (export "kubers_revision") (result i32) (i32.const 3))
  (func (export "kubers_start"))
  (func (export "kubers_buffer") (param i32) (result i32) (i32.const 4096))
  (func (export "kubers_save") (result i32) (i32.const 0))
  (func (export "kubers_load"))
  (func (export "kubers_tell") (param $kind i32) (result i32)
    (if (i32.eq (local.get $kind) (i32.const 25)) (then
      (drop (call $answer (i32.const 32) (i32.const 4)))
      (return (i32.const 1))))
    (if (i32.eq (local.get $kind) (i32.const 9)) (then
      (if (i32.gt_s (call $near (i32.const 48) (i32.const 20)) (i32.const 0)) (then
        (call $reply (i32.const 1024))
        (memory.copy (i32.const 512) (i32.const 1024) (i32.const 16))
        ;; By the first letter of the command.
        (if (i32.eq (i32.load8_u (i32.const 4100)) (i32.const 110))
          (then (drop (call $name (i32.const 512) (i32.const 23))))
          (else (drop (call $remove (i32.const 512) (i32.const 16)))))))
      (return (i32.const 1))))
    ;; Nothing of what happens each second, and nothing of blocks and players.
    (if (i32.or (i32.lt_u (local.get $kind) (i32.const 11))
                (i32.eq (local.get $kind) (i32.const 12)))
      (then (return (i32.const 0))))
    (i32.store8 (i32.const 10)
      (i32.add (i32.const 48) (i32.div_u (local.get $kind) (i32.const 10))))
    (i32.store8 (i32.const 11)
      (i32.add (i32.const 48) (i32.rem_u (local.get $kind) (i32.const 10))))
    (drop (call $announce (i32.const 0) (i32.const 12)))
    (i32.const 0)))
