.open "main.dol"
.org 0x800347c0 ; called every frame
bl main_routine
lwz r31, 0xc (sp)
lwz r0, 0x14 (sp)
mtlr r0
addi sp, sp, 0x10
blr

.org 0x80366348 ; free space for pointers
.long PATCHER_VERSION_MAJOR
.long PLAYER_NAME
.long GIVE_ITEM_ARRAY
.long SHOULD_PRINT_AP_BUFFER
.long ARCHIPELAGO_TEXT_BUFFER
.long IS_DEATH
.long DEATH_TRIGGER
.long FPS_ENHANCEMENT; fps enhancement trigger
.long 0x803789e8 ; GLobalManager Data space
.long 0x80486a00 ; MenuScriptStart pointer only active in title screen
.long 0x80486d80 ; game initialized once up to title screen
.long 0x803A0460 ; attraction ID

.org 0x80338ff8 ; globalManager vtable
.long global_manager_syscall_wrapper
.org 0x8017cc14 ; attraction data setup cmpwi r30, 0x7
cmpwi r30, 0xff
.org 0x8017cc1c ; attraction data setup cmpwi r30, 0xd
cmpwi r30, 0xff

.org 0x80124d90 ; default spawn stage
li r5, 0x2
li r4, 0x1
li r0, 0x5

.org 0x80125f70 ; spawn load from savefile
lhz r0, 0x5f02 (r31)

.org 0x8016b818 ; wrapping set_frame_limit
bl set_frame_limit_wrapper

.org 0x8016bf30 ; wrapping set_frame_limit
bl set_frame_limit_wrapper

.org 0x80075cec ; AI difficulty request
bl ai_difficulty_request_wrapper

; The HBM depends on specific order in the u8 archive, but ParkForge used archive library only supports in filename order
; home.csv moves from original entry 4 to sorted entry 5
.org 0x8002dce0
li r7, 5

; config.txt moves from original entry 5 to sorted entry 4
.org 0x8002dcf8
li r7, 4

; Use sorted entry 4 for the config.txt metadata lookup
.org 0x8002dd38
li r7, 4

.close
