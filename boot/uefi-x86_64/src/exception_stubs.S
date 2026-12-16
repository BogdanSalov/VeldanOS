/* Fatal, non-returning x86_64 early exception entry points.
 * No stack access, register use, calls, or port I/O are performed.
 * The same terminal loop is valid regardless of hardware error-code frame.
 */
.section .text.ubs_early_exceptions,"ax",@progbits
.balign 16
.global ubs_exception_0
.type ubs_exception_0, @function
ubs_exception_0:
    cli
.Lubs_exception_0_halt:
    hlt
    jmp .Lubs_exception_0_halt
.size ubs_exception_0, .-ubs_exception_0
.balign 16
.global ubs_exception_1
.type ubs_exception_1, @function
ubs_exception_1:
    cli
.Lubs_exception_1_halt:
    hlt
    jmp .Lubs_exception_1_halt
.size ubs_exception_1, .-ubs_exception_1
.balign 16
.global ubs_exception_2
.type ubs_exception_2, @function
ubs_exception_2:
    cli
.Lubs_exception_2_halt:
    hlt
    jmp .Lubs_exception_2_halt
.size ubs_exception_2, .-ubs_exception_2
.balign 16
.global ubs_exception_3
.type ubs_exception_3, @function
ubs_exception_3:
    cli
.Lubs_exception_3_halt:
    hlt
    jmp .Lubs_exception_3_halt
.size ubs_exception_3, .-ubs_exception_3
.balign 16
.global ubs_exception_4
.type ubs_exception_4, @function
ubs_exception_4:
    cli
.Lubs_exception_4_halt:
    hlt
    jmp .Lubs_exception_4_halt
.size ubs_exception_4, .-ubs_exception_4
.balign 16
.global ubs_exception_5
.type ubs_exception_5, @function
ubs_exception_5:
    cli
.Lubs_exception_5_halt:
    hlt
    jmp .Lubs_exception_5_halt
.size ubs_exception_5, .-ubs_exception_5
.balign 16
.global ubs_exception_6
.type ubs_exception_6, @function
ubs_exception_6:
    cli
.Lubs_exception_6_halt:
    hlt
    jmp .Lubs_exception_6_halt
.size ubs_exception_6, .-ubs_exception_6
.balign 16
.global ubs_exception_7
.type ubs_exception_7, @function
ubs_exception_7:
    cli
.Lubs_exception_7_halt:
    hlt
    jmp .Lubs_exception_7_halt
.size ubs_exception_7, .-ubs_exception_7
.balign 16
.global ubs_exception_8
.type ubs_exception_8, @function
ubs_exception_8:
    cli
.Lubs_exception_8_halt:
    hlt
    jmp .Lubs_exception_8_halt
.size ubs_exception_8, .-ubs_exception_8
.balign 16
.global ubs_exception_9
.type ubs_exception_9, @function
ubs_exception_9:
    cli
.Lubs_exception_9_halt:
    hlt
    jmp .Lubs_exception_9_halt
.size ubs_exception_9, .-ubs_exception_9
.balign 16
.global ubs_exception_10
.type ubs_exception_10, @function
ubs_exception_10:
    cli
.Lubs_exception_10_halt:
    hlt
    jmp .Lubs_exception_10_halt
.size ubs_exception_10, .-ubs_exception_10
.balign 16
.global ubs_exception_11
.type ubs_exception_11, @function
ubs_exception_11:
    cli
.Lubs_exception_11_halt:
    hlt
    jmp .Lubs_exception_11_halt
.size ubs_exception_11, .-ubs_exception_11
.balign 16
.global ubs_exception_12
.type ubs_exception_12, @function
ubs_exception_12:
    cli
.Lubs_exception_12_halt:
    hlt
    jmp .Lubs_exception_12_halt
.size ubs_exception_12, .-ubs_exception_12
.balign 16
.global ubs_exception_13
.type ubs_exception_13, @function
ubs_exception_13:
    cli
.Lubs_exception_13_halt:
    hlt
    jmp .Lubs_exception_13_halt
.size ubs_exception_13, .-ubs_exception_13
.balign 16
.global ubs_exception_14
.type ubs_exception_14, @function
ubs_exception_14:
    cli
.Lubs_exception_14_halt:
    hlt
    jmp .Lubs_exception_14_halt
.size ubs_exception_14, .-ubs_exception_14
.balign 16
.global ubs_exception_15
.type ubs_exception_15, @function
ubs_exception_15:
    cli
.Lubs_exception_15_halt:
    hlt
    jmp .Lubs_exception_15_halt
.size ubs_exception_15, .-ubs_exception_15
.balign 16
.global ubs_exception_16
.type ubs_exception_16, @function
ubs_exception_16:
    cli
.Lubs_exception_16_halt:
    hlt
    jmp .Lubs_exception_16_halt
.size ubs_exception_16, .-ubs_exception_16
.balign 16
.global ubs_exception_17
.type ubs_exception_17, @function
ubs_exception_17:
    cli
.Lubs_exception_17_halt:
    hlt
    jmp .Lubs_exception_17_halt
.size ubs_exception_17, .-ubs_exception_17
.balign 16
.global ubs_exception_18
.type ubs_exception_18, @function
ubs_exception_18:
    cli
.Lubs_exception_18_halt:
    hlt
    jmp .Lubs_exception_18_halt
.size ubs_exception_18, .-ubs_exception_18
.balign 16
.global ubs_exception_19
.type ubs_exception_19, @function
ubs_exception_19:
    cli
.Lubs_exception_19_halt:
    hlt
    jmp .Lubs_exception_19_halt
.size ubs_exception_19, .-ubs_exception_19
.balign 16
.global ubs_exception_20
.type ubs_exception_20, @function
ubs_exception_20:
    cli
.Lubs_exception_20_halt:
    hlt
    jmp .Lubs_exception_20_halt
.size ubs_exception_20, .-ubs_exception_20
.balign 16
.global ubs_exception_21
.type ubs_exception_21, @function
ubs_exception_21:
    cli
.Lubs_exception_21_halt:
    hlt
    jmp .Lubs_exception_21_halt
.size ubs_exception_21, .-ubs_exception_21
.balign 16
.global ubs_exception_22
.type ubs_exception_22, @function
ubs_exception_22:
    cli
.Lubs_exception_22_halt:
    hlt
    jmp .Lubs_exception_22_halt
.size ubs_exception_22, .-ubs_exception_22
.balign 16
.global ubs_exception_23
.type ubs_exception_23, @function
ubs_exception_23:
    cli
.Lubs_exception_23_halt:
    hlt
    jmp .Lubs_exception_23_halt
.size ubs_exception_23, .-ubs_exception_23
.balign 16
.global ubs_exception_24
.type ubs_exception_24, @function
ubs_exception_24:
    cli
.Lubs_exception_24_halt:
    hlt
    jmp .Lubs_exception_24_halt
.size ubs_exception_24, .-ubs_exception_24
.balign 16
.global ubs_exception_25
.type ubs_exception_25, @function
ubs_exception_25:
    cli
.Lubs_exception_25_halt:
    hlt
    jmp .Lubs_exception_25_halt
.size ubs_exception_25, .-ubs_exception_25
.balign 16
.global ubs_exception_26
.type ubs_exception_26, @function
ubs_exception_26:
    cli
.Lubs_exception_26_halt:
    hlt
    jmp .Lubs_exception_26_halt
.size ubs_exception_26, .-ubs_exception_26
.balign 16
.global ubs_exception_27
.type ubs_exception_27, @function
ubs_exception_27:
    cli
.Lubs_exception_27_halt:
    hlt
    jmp .Lubs_exception_27_halt
.size ubs_exception_27, .-ubs_exception_27
.balign 16
.global ubs_exception_28
.type ubs_exception_28, @function
ubs_exception_28:
    cli
.Lubs_exception_28_halt:
    hlt
    jmp .Lubs_exception_28_halt
.size ubs_exception_28, .-ubs_exception_28
.balign 16
.global ubs_exception_29
.type ubs_exception_29, @function
ubs_exception_29:
    cli
.Lubs_exception_29_halt:
    hlt
    jmp .Lubs_exception_29_halt
.size ubs_exception_29, .-ubs_exception_29
.balign 16
.global ubs_exception_30
.type ubs_exception_30, @function
ubs_exception_30:
    cli
.Lubs_exception_30_halt:
    hlt
    jmp .Lubs_exception_30_halt
.size ubs_exception_30, .-ubs_exception_30
.balign 16
.global ubs_exception_31
.type ubs_exception_31, @function
ubs_exception_31:
    cli
.Lubs_exception_31_halt:
    hlt
    jmp .Lubs_exception_31_halt
.size ubs_exception_31, .-ubs_exception_31
.balign 16

.section .note.GNU-stack,"",@progbits
