;; Messages, chat and map title (spec 10 §2)

(global $message_on (mut i32) (i32.const 0))
(global $message_counter (mut i32) (i32.const 0))
(global $hu_protected (mut i32) (i32.const 0))        ;; the shown message is protected
(global $hu_msgpriority (mut i32) (i32.const 0))      ;; the waiting message has priority (§2.2)
(global $chat_on (mut i32) (i32.const 0))
(global $hu_shiftdown (mut i32) (i32.const 0))
(global $hu_altdown (mut i32) (i32.const 0))
(global $hu_nobrainers (mut i32) (i32.const 0))
(global $hu_head (mut i32) (i32.const 0))
(global $hu_tail (mut i32) (i32.const 0))

(; str HU_SHIFTFROM "',-./\\`0123456789;=" ;)
(; str HU_SHIFTTO "\"<_>?!')!@#$%^&*(:+" ;)
(; str HU_DESTKEYS "gibr" ;)

;; glue: text lines: length @0, characters @4
(func $hu_clear (param $l i32)
  (i32.store (local.get $l) (i32.const 0))
  (i32.store8 offset=4 (local.get $l) (i32.const 0)))
;; spec 10 §2.1: at most 80 characters; result 0 if it didn't fit
(func $hu_addchar (param $l i32) (param $c i32) (result i32)
  (local $n i32)
  (local.set $n (i32.load (local.get $l)))
  (if (i32.ge_s (local.get $n) (i32.const 80)) (then (return (i32.const 0))))
  (i32.store8 offset=4 (i32.add (local.get $l) (local.get $n)) (local.get $c))
  (i32.store8 offset=5 (i32.add (local.get $l) (local.get $n)) (i32.const 0))
  (i32.store (local.get $l) (i32.add (local.get $n) (i32.const 1)))
  (i32.const 1))
;; glue
(func $hu_delchar (param $l i32)
  (local $n i32)
  (local.set $n (i32.load (local.get $l)))
  (if (local.get $n)
    (then
      (local.set $n (i32.sub (local.get $n) (i32.const 1)))
      (i32.store (local.get $l) (local.get $n))
      (i32.store8 offset=4 (i32.add (local.get $l) (local.get $n)) (i32.const 0)))))
;; glue
(func $hu_addstr (param $l i32) (param $s i32)
  (block $b (loop $c
    (br_if $b (i32.eqz (i32.load8_u (local.get $s))))
    (drop (call $hu_addchar (local.get $l) (i32.load8_u (local.get $s))))
    (local.set $s (i32.add (local.get $s) (i32.const 1)))
    (br $c))))
;; spec 10 §2.4: keys typed into a line; result 1 if the key belongs to the line
(func $hu_keyin (param $l i32) (param $c i32) (result i32)
  (if (i32.and (i32.ge_u (local.get $c) (i32.const 32)) (i32.le_u (local.get $c) (i32.const 95)))
    (then (drop (call $hu_addchar (local.get $l) (local.get $c))) (return (i32.const 1))))
  (if (i32.eq (local.get $c) (i32.const @KEY_BACKSPACE)) (then (call $hu_delchar (local.get $l)) (return (i32.const 1))))
  (i32.eq (local.get $c) (i32.const @KEY_ENTER)))

;; spec 10 §2.4: the table of Shift; letters become capitals
(func $hu_shift (param $c i32) (result i32)
  (local $i i32) (local $f i32)
  (if (i32.and (i32.ge_u (local.get $c) (i32.const 97)) (i32.le_u (local.get $c) (i32.const 122)))
    (then (return (i32.sub (local.get $c) (i32.const 32)))))
  (block $b (loop $l
    (local.set $f (i32.load8_u (i32.add (i32.const @STR_HU_SHIFTFROM) (local.get $i))))
    (br_if $b (i32.eqz (local.get $f)))
    (if (i32.eq (local.get $f) (local.get $c)) (then (return (i32.load8_u (i32.add (i32.const @STR_HU_SHIFTTO) (local.get $i))))))
    (local.set $i (i32.add (local.get $i) (i32.const 1)))
    (br $l)))
  (local.get $c))

;; spec 10 §2.1: draw a line; the chat line ends with `_` if it fits
(func $hu_drawline (param $l i32) (param $x i32) (param $y i32) (param $cursor i32)
  (local $i i32) (local $n i32) (local $c i32) (local $f i32) (local $w i32)
  (local.set $n (i32.load (local.get $l)))
  (block $b (loop $lp
    (br_if $b (i32.ge_s (local.get $i) (local.get $n)))
    (local.set $c (call $toupper (i32.load8_u offset=4 (i32.add (local.get $l) (local.get $i)))))
    (local.set $i (i32.add (local.get $i) (i32.const 1)))
    (if (i32.and (i32.ne (local.get $c) (i32.const 32)) (i32.and (i32.ge_u (local.get $c) (i32.const 33)) (i32.le_u (local.get $c) (i32.const 95))))
      (then
        (local.set $f (call $font_patch (i32.sub (local.get $c) (i32.const 33))))
        (local.set $w (call $pw (local.get $f)))
        (br_if $b (i32.gt_s (i32.add (local.get $x) (local.get $w)) (i32.const 320)))
        (call $V_DrawPatch (local.get $x) (local.get $y) (i32.const 0) (local.get $f))
        (local.set $x (i32.add (local.get $x) (local.get $w))))
      (else
        (local.set $x (i32.add (local.get $x) (i32.const 4)))
        (br_if $b (i32.ge_s (local.get $x) (i32.const 320)))))
    (br $lp)))
  (if (local.get $cursor)
    (then
      (local.set $f (call $font_patch (i32.const 62)))
      (if (i32.le_s (i32.add (local.get $x) (call $pw (local.get $f))) (i32.const 320))
        (then (call $V_DrawPatch (local.get $x) (local.get $y) (i32.const 0) (local.get $f)))))))

;; spec 10 §2.1: map title of the current map
(func $hu_title (result i32)
  (local $m i32) (local $e i32) (local $k i32)
  (local.set $m (global.get $gamemap))
  (local.set $e (global.get $gameepisode))
  (if (global.get $commercial)
    (then
      (if (i32.eq (global.get $gamemission) (i32.const @MISSION_PLUTONIA))
        (then (local.set $k (i32.add (i32.const @TXT_TITLE_PLUTONIA_MAP01) (i32.sub (local.get $m) (i32.const 1)))))
        (else (if (i32.eq (global.get $gamemission) (i32.const @MISSION_TNT))
          (then (local.set $k (i32.add (i32.const @TXT_TITLE_TNT_MAP01) (i32.sub (local.get $m) (i32.const 1)))))
          (else (local.set $k (i32.add (i32.const @TXT_TITLE_MAP01) (i32.sub (local.get $m) (i32.const 1))))))))
      ;; spec 16 §16.6: from MAP33 on empty up to 1.9, else on into the next lists
      (if (i32.and (i32.gt_s (local.get $m) (i32.const 32)) (i32.le_s (global.get $gameversion) (i32.const @VER_1_9)))
        (then (return (i32.const 0))))
      (if (i32.or (i32.lt_s (local.get $m) (i32.const 1)) (i32.gt_s (local.get $k) (i32.add (i32.const @TXT_TITLE_TNT_MAP01) (i32.const 31))))
        (then (return (i32.const 0))))
      (return (call $txt (local.get $k)))))
  (if (i32.eq (local.get $e) (i32.const 5)) (then (return (call $txt (i32.const @TXT_TITLE_EPISODE_5)))))
  (if (i32.or (i32.or (i32.lt_s (local.get $e) (i32.const 1)) (i32.gt_s (local.get $e) (i32.const 4)))
              (i32.or (i32.lt_s (local.get $m) (i32.const 1)) (i32.gt_s (local.get $m) (i32.const 9))))
    (then (return (i32.const 0))))
  (call $txt (i32.add (i32.const @TXT_TITLE_E1M1) (i32.add (i32.mul (i32.sub (local.get $e) (i32.const 1)) (i32.const 9)) (i32.sub (local.get $m) (i32.const 1))))))

;; glue: the font is shared with the menus
(func $HU_Init)

;; spec 10 §2.1: the local player's body was created
(func $HU_Start
  (local $i i32) (local $t i32)
  (global.set $message_on (i32.const 0))
  (global.set $hu_msgpriority (i32.const 0))
  (global.set $hu_protected (i32.const 0))
  (global.set $chat_on (i32.const 0))
  (i32.store offset=@PL_MESSAGE (call $player (global.get $consoleplayer)) (i32.const 0))
  (call $hu_clear (i32.const @HU_MSGLINE))
  (call $hu_clear (i32.const @HU_CHATLINE))
  (loop $l
    (call $hu_clear (i32.add (i32.const @HU_INPUT) (i32.mul (local.get $i) (i32.const @HU_LINESIZE))))
    (local.set $i (i32.add (local.get $i) (i32.const 1)))
    (br_if $l (i32.lt_s (local.get $i) (i32.const 4))))
  (call $hu_clear (i32.const @HU_TITLELINE))
  (local.set $t (call $hu_title))
  (if (local.get $t) (then (call $hu_addstr (i32.const @HU_TITLELINE) (local.get $t)))))

;; spec 10 §2.1: message, chat line, map title
(func $HU_Drawer
  (if (global.get $message_on) (then (call $hu_drawline (i32.const @HU_MSGLINE) (i32.const 0) (i32.const 0) (i32.const 0))))
  (if (global.get $chat_on)
    (then (call $hu_drawline (i32.const @HU_CHATLINE) (i32.const 0) (i32.add (global.get $font_height) (i32.const 1)) (i32.const 1))))
  (if (global.get $automapactive)
    (then (call $hu_drawline (i32.const @HU_TITLELINE) (i32.const 0) (i32.sub (i32.const 167) (global.get $font_height)) (i32.const 0)))))

;; spec 10 §0.5: border pattern back behind one line (with the low-detail mistake)
(func $hu_eraseline (param $y i32)
  (local $end i32) (local $ofs i32)
  (local.set $end (i32.add (i32.add (local.get $y) (global.get $font_height)) (i32.const 1)))
  (block $b (loop $l
    (br_if $b (i32.ge_s (local.get $y) (local.get $end)))
    (local.set $ofs (i32.mul (local.get $y) (i32.const 320)))
    (if (i32.or (i32.lt_s (local.get $y) (global.get $viewwindowy)) (i32.ge_s (local.get $y) (i32.add (global.get $viewwindowy) (global.get $viewheight))))
      (then (call $R_VideoErase (local.get $ofs) (i32.const 320)))
      (else
        (call $R_VideoErase (local.get $ofs) (global.get $viewwindowx))
        (call $R_VideoErase (i32.add (local.get $ofs) (i32.add (global.get $viewwindowx) (global.get $viewwidth))) (global.get $viewwindowx))))
    (local.set $y (i32.add (local.get $y) (i32.const 1)))
    (br $l))))
;; spec 10 §0.4 step 3
(func $HU_Erase
  (if (i32.or (global.get $automapactive) (i32.eq (global.get $scaledviewwidth) (i32.const 320))) (then (return)))
  (call $hu_eraseline (i32.const 0))
  (call $hu_eraseline (i32.add (global.get $font_height) (i32.const 1))))

;; spec 10 §2.4: the chat queue
(func $hu_queue (param $c i32)
  (if (i32.eq (i32.and (i32.add (global.get $hu_head) (i32.const 1)) (i32.const 127)) (global.get $hu_tail))
    (then (i32.store offset=@PL_MESSAGE (call $player (global.get $consoleplayer)) (call $txt (i32.const @TXT_CHAT_UNSENT))))
    (else
      (i32.store8 (i32.add (i32.const @HU_QUEUE) (global.get $hu_head)) (local.get $c))
      (global.set $hu_head (i32.and (i32.add (global.get $hu_head) (i32.const 1)) (i32.const 127))))))
;; spec 10 §2.4: one character for each command made
(func $HU_DequeueChatChar (result i32)
  (local $c i32)
  (if (i32.eq (global.get $hu_head) (global.get $hu_tail)) (then (return (i32.const 0))))
  (local.set $c (i32.load8_u (i32.add (i32.const @HU_QUEUE) (global.get $hu_tail))))
  (global.set $hu_tail (i32.and (i32.add (global.get $hu_tail) (i32.const 1)) (i32.const 127)))
  (local.get $c))

;; spec 10 §2.2, §2.5: once per tic of a level
(func $HU_Ticker
  (local $p i32) (local $i i32) (local $c i32) (local $in i32) (local $d i32)
  (local.set $p (call $player (global.get $consoleplayer)))
  (if (global.get $message_counter)
    (then
      (global.set $message_counter (i32.sub (global.get $message_counter) (i32.const 1)))
      (if (i32.eqz (global.get $message_counter))
        (then (global.set $message_on (i32.const 0)) (global.set $hu_protected (i32.const 0))))))
  (if (i32.or (global.get $showMessages) (global.get $hu_msgpriority))
    (then
      (if (i32.and (i32.ne (i32.load offset=@PL_MESSAGE (local.get $p)) (i32.const 0))
                   (i32.or (i32.eqz (global.get $hu_protected)) (global.get $hu_msgpriority)))
        (then
          (call $hu_clear (i32.const @HU_MSGLINE))
          (call $hu_addstr (i32.const @HU_MSGLINE) (i32.load offset=@PL_MESSAGE (local.get $p)))
          (i32.store offset=@PL_MESSAGE (local.get $p) (i32.const 0))
          (global.set $message_on (i32.const 1))
          (global.set $message_counter (i32.const 140))
          (global.set $hu_protected (global.get $hu_msgpriority))
          (global.set $hu_msgpriority (i32.const 0))))))
  (if (i32.eqz (global.get $netgame)) (then (return)))
  (loop $l
    (if (i32.and (call $playeringame (local.get $i)) (i32.ne (local.get $i) (global.get $consoleplayer)))
      (then
        (local.set $c (i32.load8_u offset=@PL_CMD_CHAT (call $player (local.get $i))))
        (if (local.get $c)
          (then
            (if (i32.le_u (local.get $c) (i32.const 5))
              (then (i32.store (i32.add (i32.const @HU_CHATDEST) (i32.shl (local.get $i) (i32.const 2))) (local.get $c)))
              (else
                (if (i32.and (i32.ge_u (local.get $c) (i32.const 97)) (i32.le_u (local.get $c) (i32.const 122)))
                  (then (local.set $c (call $hu_shift (local.get $c)))))
                (local.set $in (i32.add (i32.const @HU_INPUT) (i32.mul (local.get $i) (i32.const @HU_LINESIZE))))
                (if (i32.and (call $hu_keyin (local.get $in) (local.get $c)) (i32.eq (local.get $c) (i32.const @KEY_ENTER)))
                  (then
                    (local.set $d (i32.load (i32.add (i32.const @HU_CHATDEST) (i32.shl (local.get $i) (i32.const 2)))))
                    (if (i32.and (i32.ne (i32.load (local.get $in)) (i32.const 0))
                                 (i32.or (i32.eq (local.get $d) (i32.const 5)) (i32.eq (local.get $d) (i32.add (global.get $consoleplayer) (i32.const 1)))))
                      (then
                        (call $hu_clear (i32.const @HU_MSGLINE))
                        (call $hu_addstr (i32.const @HU_MSGLINE) (call $txt (i32.add (i32.const @TXT_CHAT_PLAYER_0) (local.get $i))))
                        (call $hu_addstr (i32.const @HU_MSGLINE) (i32.add (local.get $in) (i32.const 4)))
                        (global.set $hu_protected (i32.const 1))
                        (global.set $message_on (i32.const 1))
                        (global.set $message_counter (i32.const 140))
                        (if (global.get $commercial)
                          (then (call $S_StartSound (i32.const 0) (i32.const @SFX_RADIO)))
                          (else (if (i32.ne (global.get $gameversion) (i32.const @VER_1_2))
                            (then (call $S_StartSound (i32.const 0) (i32.const @SFX_TINK))))))))
                    (call $hu_clear (local.get $in))))))
            (i32.store8 offset=@PL_CMD_CHAT (call $player (local.get $i)) (i32.const 0))))))
    (local.set $i (i32.add (local.get $i) (i32.const 1)))
    (br_if $l (i32.lt_s (local.get $i) (i32.const 4)))))

;; spec 10 §2.3, §2.4: keys in a level
(func $HU_Responder (param $ev i32) (result i32)
  (local $type i32) (local $c i32) (local $i i32) (local $n i32) (local $eat i32) (local $m i32) (local $p i32)
  (local.set $type (i32.load (local.get $ev)))
  (local.set $c (i32.load offset=4 (local.get $ev)))
  (local.set $p (call $player (global.get $consoleplayer)))
  (if (i32.eq (local.get $c) (i32.const @KEY_RSHIFT))
    (then (global.set $hu_shiftdown (i32.eq (local.get $type) (i32.const @EV_KEYDOWN))) (return (i32.const 0))))
  (if (i32.eq (local.get $c) (i32.const @KEY_RALT))
    (then (global.set $hu_altdown (i32.eq (local.get $type) (i32.const @EV_KEYDOWN))) (return (i32.const 0))))
  (if (i32.ne (local.get $type) (i32.const @EV_KEYDOWN)) (then (return (i32.const 0))))
  (if (i32.eqz (global.get $chat_on))
    (then
      (if (i32.eq (local.get $c) (i32.const @KEY_ENTER))
        (then (global.set $message_on (i32.const 1)) (global.set $message_counter (i32.const 140)) (return (i32.const 1))))
      (if (i32.eqz (global.get $netgame)) (then (return (i32.const 0))))
      (if (i32.eq (local.get $c) (i32.const 116))
        (then (global.set $chat_on (i32.const 1)) (call $hu_clear (i32.const @HU_CHATLINE)) (call $hu_queue (i32.const 5)) (return (i32.const 1))))
      (loop $l
        (if (call $playeringame (local.get $i)) (then (local.set $n (i32.add (local.get $n) (i32.const 1)))))
        (local.set $i (i32.add (local.get $i) (i32.const 1)))
        (br_if $l (i32.lt_s (local.get $i) (i32.const 4))))
      (if (i32.le_s (local.get $n) (i32.const 2)) (then (return (i32.const 0))))
      (local.set $i (i32.const 0))
      (block $b (loop $l
        (br_if $b (i32.ge_s (local.get $i) (i32.const 4)))
        (if (i32.eq (local.get $c) (i32.load8_u (i32.add (i32.const @STR_HU_DESTKEYS) (local.get $i))))
          (then
            (if (i32.and (call $playeringame (local.get $i)) (i32.ne (local.get $i) (global.get $consoleplayer)))
              (then (global.set $chat_on (i32.const 1)) (call $hu_clear (i32.const @HU_CHATLINE)) (call $hu_queue (i32.const 5))
                    (return (i32.const 1))))
            (if (i32.eq (local.get $i) (global.get $consoleplayer))
              (then
                (global.set $hu_nobrainers (i32.add (global.get $hu_nobrainers) (i32.const 1)))
                (local.set $m (if (result i32) (i32.lt_s (global.get $hu_nobrainers) (i32.const 3)) (then (i32.const @TXT_CHAT_TO_YOURSELF_1))
                  (else (if (result i32) (i32.lt_s (global.get $hu_nobrainers) (i32.const 6)) (then (i32.const @TXT_CHAT_TO_YOURSELF_2))
                    (else (if (result i32) (i32.lt_s (global.get $hu_nobrainers) (i32.const 9)) (then (i32.const @TXT_CHAT_TO_YOURSELF_3))
                      (else (if (result i32) (i32.lt_s (global.get $hu_nobrainers) (i32.const 32)) (then (i32.const @TXT_CHAT_TO_YOURSELF_4))
                        (else (i32.const @TXT_CHAT_TO_YOURSELF_5))))))))))
                (i32.store offset=@PL_MESSAGE (local.get $p) (call $txt (local.get $m)))))))
        (local.set $i (i32.add (local.get $i) (i32.const 1)))
        (br $l)))
      (return (i32.const 0))))
  ;; typing
  (if (global.get $hu_altdown)
    (then
      (local.set $c (i32.sub (local.get $c) (i32.const 48)))
      (if (i32.gt_u (local.get $c) (i32.const 9)) (then (return (i32.const 0))))
      (local.set $m (call $txt (i32.add (i32.const @TXT_CHAT_MACRO_0) (local.get $c))))
      (call $hu_queue (i32.const @KEY_ENTER))
      (local.set $i (local.get $m))
      (block $b (loop $l
        (br_if $b (i32.eqz (i32.load8_u (local.get $i))))
        (call $hu_queue (i32.load8_u (local.get $i)))
        (local.set $i (i32.add (local.get $i) (i32.const 1)))
        (br $l)))
      (call $hu_queue (i32.const @KEY_ENTER))
      (global.set $chat_on (i32.const 0))
      (call $strcpy (i32.const @HU_LASTMSG) (local.get $m))
      (i32.store offset=@PL_MESSAGE (local.get $p) (i32.const @HU_LASTMSG))
      (return (i32.const 1))))
  (if (i32.or (global.get $hu_shiftdown) (i32.and (i32.ge_u (local.get $c) (i32.const 97)) (i32.le_u (local.get $c) (i32.const 122))))
    (then (local.set $c (call $hu_shift (local.get $c)))))
  (local.set $eat (call $hu_keyin (i32.const @HU_CHATLINE) (local.get $c)))
  (if (local.get $eat) (then (call $hu_queue (local.get $c))))
  (if (i32.eq (local.get $c) (i32.const @KEY_ENTER))
    (then
      (global.set $chat_on (i32.const 0))
      (if (i32.load (i32.const @HU_CHATLINE))
        (then
          (call $strcpy (i32.const @HU_LASTMSG) (i32.add (i32.const @HU_CHATLINE) (i32.const 4)))
          (i32.store offset=@PL_MESSAGE (local.get $p) (i32.const @HU_LASTMSG))))))
  (local.get $eat))
