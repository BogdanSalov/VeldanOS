.global auren_exception_0
auren_exception_0:
 cli
 cld
 mov edi, 0
 and rsp, -16
 call auren_exception_fatal
 ud2
.global auren_exception_1
auren_exception_1:
 cli
 cld
 mov edi, 1
 and rsp, -16
 call auren_exception_fatal
 ud2
.global auren_exception_2
auren_exception_2:
 cli
 cld
 mov edi, 2
 and rsp, -16
 call auren_exception_fatal
 ud2
.global auren_exception_3
auren_exception_3:
 cli
 cld
 mov edi, 3
 and rsp, -16
 call auren_exception_fatal
 ud2
.global auren_exception_4
auren_exception_4:
 cli
 cld
 mov edi, 4
 and rsp, -16
 call auren_exception_fatal
 ud2
.global auren_exception_5
auren_exception_5:
 cli
 cld
 mov edi, 5
 and rsp, -16
 call auren_exception_fatal
 ud2
.global auren_exception_6
auren_exception_6:
 cli
 cld
 mov edi, 6
 and rsp, -16
 call auren_exception_fatal
 ud2
.global auren_exception_7
auren_exception_7:
 cli
 cld
 mov edi, 7
 and rsp, -16
 call auren_exception_fatal
 ud2
.global auren_exception_8
auren_exception_8:
 cli
 cld
 mov edi, 8
 and rsp, -16
 call auren_exception_fatal
 ud2
.global auren_exception_9
auren_exception_9:
 cli
 cld
 mov edi, 9
 and rsp, -16
 call auren_exception_fatal
 ud2
.global auren_exception_10
auren_exception_10:
 cli
 cld
 mov edi, 10
 and rsp, -16
 call auren_exception_fatal
 ud2
.global auren_exception_11
auren_exception_11:
 cli
 cld
 mov edi, 11
 and rsp, -16
 call auren_exception_fatal
 ud2
.global auren_exception_12
auren_exception_12:
 cli
 cld
 mov edi, 12
 and rsp, -16
 call auren_exception_fatal
 ud2
.global auren_exception_13
auren_exception_13:
 cli
 cld
 mov edi, 13
 and rsp, -16
 call auren_exception_fatal
 ud2
.global auren_exception_14
auren_exception_14:
 cli
 cld
 mov edi, 14
 and rsp, -16
 call auren_exception_fatal
 ud2
.global auren_exception_15
auren_exception_15:
 cli
 cld
 mov edi, 15
 and rsp, -16
 call auren_exception_fatal
 ud2
.global auren_exception_16
auren_exception_16:
 cli
 cld
 mov edi, 16
 and rsp, -16
 call auren_exception_fatal
 ud2
.global auren_exception_17
auren_exception_17:
 cli
 cld
 mov edi, 17
 and rsp, -16
 call auren_exception_fatal
 ud2
.global auren_exception_18
auren_exception_18:
 cli
 cld
 mov edi, 18
 and rsp, -16
 call auren_exception_fatal
 ud2
.global auren_exception_19
auren_exception_19:
 cli
 cld
 mov edi, 19
 and rsp, -16
 call auren_exception_fatal
 ud2
.global auren_exception_20
auren_exception_20:
 cli
 cld
 mov edi, 20
 and rsp, -16
 call auren_exception_fatal
 ud2
.global auren_exception_21
auren_exception_21:
 cli
 cld
 mov edi, 21
 and rsp, -16
 call auren_exception_fatal
 ud2
.global auren_exception_22
auren_exception_22:
 cli
 cld
 mov edi, 22
 and rsp, -16
 call auren_exception_fatal
 ud2
.global auren_exception_23
auren_exception_23:
 cli
 cld
 mov edi, 23
 and rsp, -16
 call auren_exception_fatal
 ud2
.global auren_exception_24
auren_exception_24:
 cli
 cld
 mov edi, 24
 and rsp, -16
 call auren_exception_fatal
 ud2
.global auren_exception_25
auren_exception_25:
 cli
 cld
 mov edi, 25
 and rsp, -16
 call auren_exception_fatal
 ud2
.global auren_exception_26
auren_exception_26:
 cli
 cld
 mov edi, 26
 and rsp, -16
 call auren_exception_fatal
 ud2
.global auren_exception_27
auren_exception_27:
 cli
 cld
 mov edi, 27
 and rsp, -16
 call auren_exception_fatal
 ud2
.global auren_exception_28
auren_exception_28:
 cli
 cld
 mov edi, 28
 and rsp, -16
 call auren_exception_fatal
 ud2
.global auren_exception_29
auren_exception_29:
 cli
 cld
 mov edi, 29
 and rsp, -16
 call auren_exception_fatal
 ud2
.global auren_exception_30
auren_exception_30:
 cli
 cld
 mov edi, 30
 and rsp, -16
 call auren_exception_fatal
 ud2
.global auren_exception_31
auren_exception_31:
 cli
 cld
 mov edi, 31
 and rsp, -16
 call auren_exception_fatal
 ud2
.section .rodata
.balign 8
.global auren_exception_table
auren_exception_table:
.quad auren_exception_0
.quad auren_exception_1
.quad auren_exception_2
.quad auren_exception_3
.quad auren_exception_4
.quad auren_exception_5
.quad auren_exception_6
.quad auren_exception_7
.quad auren_exception_8
.quad auren_exception_9
.quad auren_exception_10
.quad auren_exception_11
.quad auren_exception_12
.quad auren_exception_13
.quad auren_exception_14
.quad auren_exception_15
.quad auren_exception_16
.quad auren_exception_17
.quad auren_exception_18
.quad auren_exception_19
.quad auren_exception_20
.quad auren_exception_21
.quad auren_exception_22
.quad auren_exception_23
.quad auren_exception_24
.quad auren_exception_25
.quad auren_exception_26
.quad auren_exception_27
.quad auren_exception_28
.quad auren_exception_29
.quad auren_exception_30
.quad auren_exception_31
