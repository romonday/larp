// The entries of `by_hash::CODE`: data only, read by the code there (which says what
// an entry means); not part of the translator's identity (`crate::sources`): each
// program's cache key takes what applies to it (`crate::emit::rules_for`).
{
// PS_PedTexturedCutOutTint_Zero's entry into its ordered section with no earlier wave to
// wait for: the stretch of the entries of its ten builds below, from the first read of
// s18 (+0x00) to the last read of the exiting wave's id (+0x88). The words are those of
// the title's code but the nine marked.
const POPS_NOTHING_TO_WAIT_FOR: &[u32] = &[
    0xBE81_0380, // +0x00 s_mov_b32 s1, 0 (s_bfe_u32 s1, s18, 28, 2 in the title's code: the packer)
    0xBF80_0000, // +0x04 s_nop 0 (the literal of the s_bfe_u32)
    0x7E18_0F0C, // +0x08 v_cvt_u32_f32 v12, v12
    0x7E1C_0F0E, // +0x0c v_cvt_u32_f32 v14, v14
    0xBE82_0381, // +0x10 s_mov_b32 s2, 1 (s_bfe_u32 s2, s18, 0, 10: the wave's own id)
    0xBF80_0000, // +0x14 s_nop 0
    0x7E16_0F0B, // +0x18 v_cvt_u32_f32 v11, v11
    0x8F01_8101, // +0x1c s_lshl_b32 s1, s1, 1
    0x3418_1886, // +0x20 v_lshlrev_b32 v12, 6, v12
    0x341C_1C8B, // +0x24 v_lshlrev_b32 v14, 11, v14
    0xBE85_0380, // +0x28 s_mov_b32 s5, 0 (s_bfe_u32 s5, s18, 16, 10: the newest overlapped wave's id)
    0xBF80_0000, // +0x2c s_nop 0
    0xBE84_0702, // +0x30 s_not_b32 s4, s2
    0xBE80_0380, // +0x34 s_mov_b32 s0, 0 (s_lshr_b32 s0, s18, 31: whether an earlier wave overlaps)
    0x8801_8101, // +0x38 s_or_b32 s1, s1, 1
    0x8105_0405, // +0x3c s_add_i32 s5, s5, s4
    0xD772_000B, // +0x40 v_or3_b32 v11, v12, v11, v14
    0x043A_170C, // +0x44
    0x7E08_0F04, // +0x48 v_cvt_u32_f32 v4, v4
    0xBF06_8000, // +0x4c s_cmp_eq_u32 s0, 0
    0xB981_1019, // +0x50 s_setreg_b32 hwreg(HW_REG_POPS_PACKER, 0, 3), s1
    0x8580_807E, // +0x54 s_cselect_b64 s[0:1], exec, 0
    0x8102_0481, // +0x58 s_add_i32 s2, 1, s4 (src_pops_exiting_wave_id for the 1)
    0x3418_1690, // +0x5c v_lshlrev_b32 v12, 16, v11
    0x3616_08FF, // +0x60 v_and_b32 v11, lit(0x0000ffff), v4
    0x0000_FFFF, // +0x64
    0xBF08_0502, // +0x68 s_cmp_gt_u32 s2, s5
    0x8582_807E, // +0x6c s_cselect_b64 s[2:3], exec, 0
    0xD76F_0004, // +0x70 v_lshl_or_b32 v4, v11, 4, 15
    0x023D_090B, // +0x74
    0x8880_0200, // +0x78 s_or_b64 s[0:1], s[0:1], s[2:3]
    0x87EA_007E, // +0x7c s_and_b64 vcc, exec, s[0:1]
    0xBF87_0004, // +0x80 s_cbranch_vccnz to +0x94 (past the wait)
    0xBF8E_FFFF, // +0x84 s_sleep 0xffff
    0x8100_0481, // +0x88 s_add_i32 s0, 1, s4 (src_pops_exiting_wave_id for the 1)
];
&[
    // CS_DefragHeap_ComputeRelocations: thread groups of 128, two console waves, LDS.
    //
    // What the program does, between its `s_barrier`s (LDS offsets in bytes):
    //   0x000-0x0b0  thread 0 zeroes LDS[0], [4], [8] and copies six constants to [12]..[32].
    //   0x0b4-0x5e4  the scan. Threads 0..63 (`v_cmpx_gt_u32 64, v0` at 0xcc: console wave 0)
    //                walk the heap's blocks up from the first (LDS[20]) and list the free ones
    //                of two units or more: tag word to LDS[0x2024 + 4n], footer offset to
    //                LDS[0x3024 + 4n], count in LDS[4]. Threads 64..127 (the other lanes, 0x34c:
    //                wave 1) walk down from the last block's footer (LDS[16]) and list the used
    //                ones: tag word to LDS[0x24 + 4n], header offset to LDS[0x1024 + 4n], count
    //                in LDS[0].
    //   0x5e8-0x618  thread 0 clamps both counts to the lists' capacity (LDS[12]).
    //   0x61c-0x8f4  every thread t takes the used blocks t, t + 128, ... and looks for room in
    //                the free blocks in list order, claiming it with `ds_cmpst_rtn_b32` on the
    //                free block's word (retried until it holds or the room is gone); a block
    //                that found room takes a slot of the output with `ds_add_rtn_u32` on LDS[8].
    //   0x8f8-0xa68  per thread: the lists' tags written back to the heap.
    //   0xa6c-       thread 0 writes (LDS[8], 1, 1), the number of moves, to a buffer of its
    //                own (by its shape the arguments of a later dispatch).
    //
    // What the two console waves of a group share through LDS. In the scan: nothing but the
    // constants thread 0 wrote before the first barrier. Wave 0 reads and writes LDS[4] and the
    // lists at 0x2024 and 0x3024 only; wave 1 LDS[0] and the lists at 0x24 and 0x1024 only.
    // After the barrier at 0x5e4 they share everything, and the code is written for that: the
    // counts and the lists are only read (0x624-0x6cc, 0x8cc, 0x900-0xa28) except the free
    // blocks' words, which change by compare-and-store alone (0x7a4), and LDS[8], by atomic
    // add alone (0x898). No lane relies on what another lane of its wave did an instruction
    // earlier, so from 0x5e4 on the program is right a lane at a time, as every multi-wave
    // program with LDS is translated; the order in which threads win a free block or an output
    // slot is as open on the console (its two waves race) as on the host.
    //
    // The scan is the part that needs a wave of 64, and no exchange between host waves can
    // give it one: the two console waves run different loops for different numbers of rounds,
    // so a group barrier inside either would wait for threads that never come. But the scan is
    // a serial walk that the console only spreads over a wave. Each round takes the next 64
    // blocks: lane i walks i blocks on from the round's first (0x15c-0x1d0, the loop that ends
    // for a lane when `s21 >= v0`) and holds block i, or -1 once the walk passes the heap's
    // end (0x154, 0x1c8); the lanes whose block qualifies (0x214-0x234) take the list slots
    // LDS[4] + `v_mbcnt` (0x24c-0x26c) and store while the slot is below the capacity
    // (0x274-0x288); lane 63 adds `s_bcnt1_i32_b64` of them to LDS[4] (0x2b4-0x2c4) and, if
    // it held a block, the list is not full and the heap not at its end, steps to block 64
    // (0x2d8-0x31c), which `v_readlane_b32 ..., 63` hands the next round as its first
    // (0x32c-0x348). So block n of the walk is lane n % 64 of round n / 64, its list slot is
    // the number of qualifying blocks before it, and the walk goes on, round by round, to the
    // heap's end or to the first round's end at which the count has reached the capacity
    // (blocks that qualify past the capacity are counted and not stored; the clamp at 0x5e8
    // takes the count back). Wave 1's scan (0x34c-0x5d8) is the same downwards with `v0 - 64`
    // for the lane, a signed compare against the first block (0x3f4, 0x468, 0x578) and "used"
    // (0x4b8) for the test.
    //
    // The replacement is that walk, done once by one lane for each console wave (thread 0
    // for wave 0, thread 64 for wave 1; all other threads skip it): the same blocks' tags
    // loaded (each once, where the console's lanes load it up to 64 times over) and no
    // other dword of the heap, the same words to the same LDS dwords, the same final counts.
    // It keeps the console's rounds (an inner loop of 64, an outer one), so no loop runs
    // more often than the console's, which matters where the translation cuts loops short
    // (`lower::LOOP_LIMIT`). It has no cross-lane instruction, and it is itself valid console
    // code with the same result. Registers: it writes v5..v12 and s2, s3, which the code after
    // 0x5dc sets before reading (the console's scan leaves v2, v5..v11, v14, v15 and
    // s2..s7, s14, s18..s25 behind as scratch too); it reads v0, v4, v24, v25 and the heap's
    // descriptor (s8..s11) and touches no other register.
    //
    // Checked outside the translator by interpreting both codes, the console's in waves of 64
    // and the replacement a lane at a time, on well-formed and on arbitrary heaps: LDS after
    // the scan and the heap dwords read are identical, and so are the program's final outputs
    // wherever the order of the atomics is fixed.
    // The program 02384a60fda6f2d0 (the first 16 hex digits of its container's BLAKE3).
    Code {
        len: 2880,
        fnv: 0xbb0a_7864_d480_5479,
        from: 0xcc,
        to: 0x5dc,
        every_host: false,
        words: DEFRAG_SCAN,
    },
    // The same program in another build, 22338086ea4c5364: 2880 bytes too, and outside
    // 0xcc..0x5dc its instruction words are those of 02384a60fda6f2d0 but for the payloads of the
    // two `v_nop`s at 0x0 and 0xc. Inside, the compiler ordered independent instructions
    // otherwise: the moves at 0x130/0x138, 0x208/0x20c and 0x3d4/0x3d8 swapped, the operands of
    // `s_and_b64` at 0x230 commuted. So what the replacement reads (v0, v4, v24, v25, s8..s11,
    // set before 0xcc) and what the code after 0x5dc reads of it are the same.
    Code {
        len: 2880,
        fnv: 0xd18d_1f34_9527_02ae,
        from: 0xcc,
        to: 0x5dc,
        every_host: false,
        words: DEFRAG_SCAN,
    },
    // CalcChunkOffsets (the tessellation's compute pass): the mesh dispatch record it writes.
    //
    // A mesh dispatch of the console has one dimension. Its indirect signature is a single
    // mesh argument of 12 bytes (the title's descriptor at 0x1424794E8), its direct call is
    // always (x, 1, 1) (`gctx_dispatch_mesh` 0x14555E640), and the console's mesh programs
    // read the group's x alone: a record means x groups whatever its second and third
    // dwords hold. On the host the same 12 bytes are the three counts of `DispatchMesh`, and
    // the dispatch runs x * y * z groups. The host reads the record itself, so the rule
    // "x groups" can be kept only where a record is written. Every writer of mesh records
    // stores (x, 1, 1) (the batch cull's InitArgs; the frame heap's defaults, the title's
    // constant at 0x14615D5E0) but this program: at 0x24c it stores v[4:7] = (the groups of
    // the three chunk sizes summed at 0x224, 0, 0, 0), the record
    // `pass_meshlet_tess_draw_groups_q` 0x14325B330 executes, which on the host is a dispatch
    // of x * 0 * 0 groups: every tessellated draw empty.
    //
    // The replacement stores (x, 1, 1, 0): the two moves of 0 into v5 and v6 at 0x1c4 and
    // 0x1c8 become moves of 1. Nothing reads v5 or v6 between them and the store at 0x24c
    // (the stores at 0x230-0x240 take v[14:17], v[0:3] and v[10:13]), and v7, the record's
    // fourth dword, stays 0. On the console the code is as valid and draws the same.
    // The program 792af18f4ca4c474 (the first 16 hex digits of its container's BLAKE3).
    Code {
        len: 768,
        fnv: 0x89a2_528d_b866_59d0,
        from: 0x1c4,
        to: 0x1cc,
        every_host: true,
        words: &[
            0x7E0A_0281, // 1c4 v_mov_b32 v5, 1
            0x7E0C_0281, // 1c8 v_mov_b32 v6, 1
        ],
    },
    // PS_PedTexturedCutOutTint_Zero, ten builds: the console's lowering of rasterizer-ordered
    // views (primitive-ordered pixel shading). Their stage word SPI_SHADER_PGM_RSRC2_PS (stage
    // data +0x128) has LOAD_COLLISION_WAVEID (bit 25) set, the only ten of the title's pixel
    // programs with it, so the hardware loads the collision wave id into s18, the register
    // after the user registers. The stretch (`POPS_NOTHING_TO_WAIT_FOR`, at 0x2d3c in the
    // builds of 12,544 bytes of code and at 0x2f94 in those of 13,120; the same words in all
    // ten) decodes it: bits 28-29 the packer, written to HW_REG_POPS_PACKER (+0x50); bits 0-9
    // the wave's own id; bits 16-25 the newest earlier wave that covers a pixel of this one;
    // bit 31 whether there is one. With bit 31 clear, s[0:1] = EXEC (+0x54) and the branch at
    // +0x80 skips the wait; else, unless the newest overlapped wave has already gone, the wave
    // sleeps at +0x84 and reads src_pops_exiting_wave_id (operand 239) until it has. Behind
    // the stretch the program reads and writes three UAVs at the pixel (the images of the
    // table at 0x1de0, 0x1e00, 0x1e60: loads with glc dlc, stores with glc) and sends
    // MSG_ORDERED_PS_DONE.
    //
    // The host has neither value, and the translator refuses both. The replacement decodes
    // the collision wave id 1 (wave 1, packer 0, nothing overlapping: bit 31 clear) and reads
    // 1 for the exiting wave. For a wave that has nothing to wait for, that is the title's own
    // path: s[0:1] = EXEC, the branch skips the wait. What differs is only in values nothing
    // reads behind the stretch: s1, s2, s4, s5, SCC and the packer's field (s[0:1], s[4:5] and
    // VCC are written right after it, s[2:3] before any read on either way on, the fall-through
    // and the branch to the end of the section). The exiting id is 1 and not 0 so that the
    // loop, if it were entered, would leave after one round (1 + !1 = 0xffffffff is above
    // s5 = 0 + !1); with 0 it would never leave.
    //
    // Every wave so runs the section at once, with no wait of its own: the ordering the
    // console's wait gives comes from the three UAVs declared rasterizer ordered
    // (`by_hash::ORDERED_VIEWS`), under which the host orders the accesses of overlapping
    // fragments at one pixel in primitive order.
    // The program 8c5ae9ea0f2158eb (the first 16 hex digits of its container's BLAKE3).
    Code {
        len: 12544,
        fnv: 0xc0b5_fee4_8189_eac6,
        from: 0x2d3c,
        to: 0x2dc8,
        every_host: true,
        words: POPS_NOTHING_TO_WAIT_FOR,
    },
    // The same, a76619e2dcb45652.
    Code {
        len: 12544,
        fnv: 0x0d3d_a701_c314_2bfc,
        from: 0x2d3c,
        to: 0x2dc8,
        every_host: true,
        words: POPS_NOTHING_TO_WAIT_FOR,
    },
    // The same, aafcf40b30b9df18.
    Code {
        len: 12544,
        fnv: 0x9dae_2159_b3ba_f2da,
        from: 0x2d3c,
        to: 0x2dc8,
        every_host: true,
        words: POPS_NOTHING_TO_WAIT_FOR,
    },
    // The same, c1dacd75698a5db8.
    Code {
        len: 12544,
        fnv: 0x360c_f888_fda3_ba53,
        from: 0x2d3c,
        to: 0x2dc8,
        every_host: true,
        words: POPS_NOTHING_TO_WAIT_FOR,
    },
    // The same, c94ff21793ffd81e.
    Code {
        len: 12544,
        fnv: 0xb9e3_5213_7512_6957,
        from: 0x2d3c,
        to: 0x2dc8,
        every_host: true,
        words: POPS_NOTHING_TO_WAIT_FOR,
    },
    // The same, f0296ce9fbe481cb.
    Code {
        len: 12544,
        fnv: 0x6e52_c079_642e_05b6,
        from: 0x2d3c,
        to: 0x2dc8,
        every_host: true,
        words: POPS_NOTHING_TO_WAIT_FOR,
    },
    // The same, 09cee52e3ebbdf51.
    Code {
        len: 13120,
        fnv: 0xafe8_a8de_c021_bf16,
        from: 0x2f94,
        to: 0x3020,
        every_host: true,
        words: POPS_NOTHING_TO_WAIT_FOR,
    },
    // The same, 1b1bee1ab00a82b5.
    Code {
        len: 13120,
        fnv: 0x666d_e27d_4f9d_bbb1,
        from: 0x2f94,
        to: 0x3020,
        every_host: true,
        words: POPS_NOTHING_TO_WAIT_FOR,
    },
    // The same, 5ac9e7769a54e90c.
    Code {
        len: 13120,
        fnv: 0x05f9_7ee1_33cf_94b3,
        from: 0x2f94,
        to: 0x3020,
        every_host: true,
        words: POPS_NOTHING_TO_WAIT_FOR,
    },
    // The same, bb3f113d13bd2788.
    Code {
        len: 13120,
        fnv: 0x3865_f318_9dcb_baa7,
        from: 0x2f94,
        to: 0x3020,
        every_host: true,
        words: POPS_NOTHING_TO_WAIT_FOR,
    },
    // PS_VoxelizeVisiblity: v56 is a park for scalars, lanes 0-4 (`v_writelane_b32` /
    // `v_readlane_b32`, and no other instruction names v56). The lane mask s[34:35] is parked
    // in lanes 3 and 4 at 0xa18/0xa38 and taken back at 0xe44/0xe4c; later, in the block
    // 0x2dac-0x31f0, which only the fall-through enters and leaves (no branch from outside
    // lands in 0x2dfc-0x3188 and none inside leaves it), s59 alone is parked in lane 3
    // (0x2df8) and taken back (0x3184). Where the two ways meet behind that block (0x3378),
    // the translator holds lane 3 as a mask on one edge and an opaque scalar on the other, and
    // refuses the program at 0x1020 ("an opaque lane mask"), though nothing reads lane 3 after
    // 0x3184 (the only later read of v56 is lane 0, at 0x3c6c, and no branch goes back to
    // 0xe44).
    //
    // The replacement parks s59 in lane 5, which no instruction of the program writes or
    // reads: the lane operand of the `v_writelane_b32` at 0x2df8 (its second word, 0x2dfc) and
    // of the `v_readlane_b32` at 0x3184 (0x3188). The write dominates the read and nothing
    // between writes lane 5, so s59 comes back the same, and lane 3 keeps the mask's low word,
    // which nothing reads either. On the console the code is as valid and does the same. The
    // stretch is every word from 0x2df8 to 0x3188 (whole instructions, from the
    // `v_writelane_b32` to the `v_readlane_b32`), the title's but those two.
    // The program 405bfb31f54125ae (the first 16 hex digits of its container's BLAKE3).
    Code {
        len: 17024,
        fnv: 0xa936_ffd2_ae90_59be,
        from: 0x2df8,
        to: 0x318c,
        every_host: true,
        words: &[
                0xD761_0038, // 2df8 v_writelane_b32 v56, s59 (the lane in the next word)
                0x0001_0A3B, // 2dfc the lane of v_writelane_b32 v56, s59 at 0x2df8: 5 (3 in the title's code)
                0xF408_1504, // 2e00 s_load_dwordx4 s[84:87], s[8:9], 0x000060
                0xFA00_0060, // 2e04
                0x812E_FF68, // 2e08 s_add_i32 s46, s104, lit(0x00000850)
                0x0000_0850, // 2e0c
                0xBE80_045E, // 2e10 s_mov_b64 s[0:1], s[94:95]
                0xBF8C_C07F, // 2e14 s_waitcnt lgkmcnt(0)
                0xF430_052A, // 2e18 s_buffer_load_dwordx16 s[20:35], s[84:87], s31
                0x3E00_0000, // 2e1c
                0xF430_0C2A, // 2e20 s_buffer_load_dwordx16 s[48:63], s[84:87], s92
                0xB800_0000, // 2e24
                0xBF8C_C07F, // 2e28 s_waitcnt lgkmcnt(0)
                0x7E10_0218, // 2e2c v_mov_b32 v8, s24
                0x0210_1014, // 2e30 v_cndmask_b32 v8, s20, v8, vcc
                0xD501_0008, // 2e34 v_cndmask_b32 v8, v8, s28, s[2:3]
                0x0008_3908, // 2e38
                0xD501_0008, // 2e3c v_cndmask_b32 v8, v8, s32, s[4:5]
                0x0010_4108, // 2e40
                0xD501_0008, // 2e44 v_cndmask_b32 v8, v8, s48, s[6:7]
                0x0018_6108, // 2e48
                0xF430_092A, // 2e4c s_buffer_load_dwordx16 s[36:51], s[84:87], s46
                0x5C00_0000, // 2e50
                0xD501_0008, // 2e54 v_cndmask_b32 v8, v8, s52, s[18:19]
                0x0048_6908, // 2e58
                0xD501_0008, // 2e5c v_cndmask_b32 v8, v8, s56, s[12:13]
                0x0030_7108, // 2e60
                0xD501_0008, // 2e64 v_cndmask_b32 v8, v8, s60, s[16:17]
                0x0040_7908, // 2e68
                0xF430_0D2A, // 2e6c s_buffer_load_dwordx16 s[52:67], s[84:87], s88
                0xB000_0000, // 2e70
                0xBF8C_C07F, // 2e74 s_waitcnt lgkmcnt(0)
                0xBEC2_047E, // 2e78 s_mov_b64 s[66:67], exec
                0x3412_1084, // 2e7c v_lshlrev_b32 v9, 4, v8
                0x7E10_0238, // 2e80 v_mov_b32 v8, s56
                0x0210_1034, // 2e84 v_cndmask_b32 v8, s52, v8, vcc
                0xD501_0008, // 2e88 v_cndmask_b32 v8, v8, s60, s[2:3]
                0x0008_7908, // 2e8c
                0xD501_0008, // 2e90 v_cndmask_b32 v8, v8, s64, s[4:5]
                0x0010_8108, // 2e94
                0xBEC0_047E, // 2e98 s_mov_b64 s[64:65], exec
                0xD501_0008, // 2e9c v_cndmask_b32 v8, v8, s36, s[6:7]
                0x0018_4908, // 2ea0
                0xD501_0008, // 2ea4 v_cndmask_b32 v8, v8, s40, s[18:19]
                0x0048_5108, // 2ea8
                0xD501_0008, // 2eac v_cndmask_b32 v8, v8, s44, s[12:13]
                0x0030_5908, // 2eb0
                0xD501_0008, // 2eb4 v_cndmask_b32 v8, v8, s48, s[16:17]
                0x0040_6108, // 2eb8
                0x341C_1085, // 2ebc v_lshlrev_b32 v14, 5, v8
                0x7E28_0509, // 2ec0 v_readfirstlane_b32 s20, v9
                0x7DA4_1214, // 2ec4 v_cmpx_eq_u32 exec, s20, v9
                0xBEC4_047E, // 2ec8 s_mov_b64 s[68:69], exec
                0xBEC6_047E, // 2ecc s_mov_b64 s[70:71], exec
                0x7E30_050E, // 2ed0 v_readfirstlane_b32 s24, v14
                0x7DA4_1C18, // 2ed4 v_cmpx_eq_u32 exec, s24, v14
                0xF408_0F07, // 2ed8 s_load_dwordx4 s[60:63], s[14:15], s20
                0x2800_0000, // 2edc
                0xF40C_0D31, // 2ee0 s_load_dwordx8 s[52:59], s[98:99], s24
                0x3000_0000, // 2ee4
                0xBF8C_C07F, // 2ee8 s_waitcnt lgkmcnt(0)
                0xBF80_0000, // 2eec s_nop 0x0000
                0xBF80_0000, // 2ef0 s_nop 0x0000
                0xF080_010A, // 2ef4 image_sample v8, [v28,v29], s[52:59], s[60:63] dim:SQ_RSRC_IMG_2D
                0x01ED_081C, // 2ef8
                0x0000_001D, // 2efc
                0xBEC6_3A46, // 2f00 s_andn2_wrexec_b64 s[70:71], s[70:71]
                0xBF89_FFF2, // 2f04 s_cbranch_execnz label_2ED0
                0xBEFE_0444, // 2f08 s_mov_b64 exec, s[68:69]
                0xBEC2_3A42, // 2f0c s_andn2_wrexec_b64 s[66:67], s[66:67]
                0xBF89_FFEB, // 2f10 s_cbranch_execnz label_2EC0
                0xBEFE_0440, // 2f14 s_mov_b64 exec, s[64:65]
                0xF430_112A, // 2f18 s_buffer_load_dwordx16 s[68:83], s[84:87], s88
                0xB000_0000, // 2f1c
                0x7E12_0219, // 2f20 v_mov_b32 v9, s25
                0xF430_0D2A, // 2f24 s_buffer_load_dwordx16 s[52:67], s[84:87], s92
                0xB800_0000, // 2f28
                0xBE98_047E, // 2f2c s_mov_b64 s[24:25], exec
                0x0212_1215, // 2f30 v_cndmask_b32 v9, s21, v9, vcc
                0xBE94_047E, // 2f34 s_mov_b64 s[20:21], exec
                0xD501_0009, // 2f38 v_cndmask_b32 v9, v9, s29, s[2:3]
                0x0008_3B09, // 2f3c
                0xD501_0009, // 2f40 v_cndmask_b32 v9, v9, s33, s[4:5]
                0x0010_4309, // 2f44
                0xBF8C_C07F, // 2f48 s_waitcnt lgkmcnt(0)
                0x7E1C_0249, // 2f4c v_mov_b32 v14, s73
                0xD501_0009, // 2f50 v_cndmask_b32 v9, v9, s53, s[6:7]
                0x0018_6B09, // 2f54
                0x021C_1C45, // 2f58 v_cndmask_b32 v14, s69, v14, vcc
                0xD501_0009, // 2f5c v_cndmask_b32 v9, v9, s57, s[18:19]
                0x0048_7309, // 2f60
                0xD501_000E, // 2f64 v_cndmask_b32 v14, v14, s77, s[2:3]
                0x0008_9B0E, // 2f68
                0xD501_0009, // 2f6c v_cndmask_b32 v9, v9, s61, s[12:13]
                0x0030_7B09, // 2f70
                0xD501_000E, // 2f74 v_cndmask_b32 v14, v14, s81, s[4:5]
                0x0010_A30E, // 2f78
                0xD501_0009, // 2f7c v_cndmask_b32 v9, v9, s65, s[16:17]
                0x0040_8309, // 2f80
                0xD501_000E, // 2f84 v_cndmask_b32 v14, v14, s37, s[6:7]
                0x0018_4B0E, // 2f88
                0xD501_000E, // 2f8c v_cndmask_b32 v14, v14, s41, s[18:19]
                0x0048_530E, // 2f90
                0xD501_000E, // 2f94 v_cndmask_b32 v14, v14, s45, s[12:13]
                0x0030_5B0E, // 2f98
                0xD501_000F, // 2f9c v_cndmask_b32 v15, v14, s49, s[16:17]
                0x0040_630E, // 2fa0
                0x341C_1284, // 2fa4 v_lshlrev_b32 v14, 4, v9
                0x341E_1E85, // 2fa8 v_lshlrev_b32 v15, 5, v15
                0xBF80_0000, // 2fac s_nop 0x0000
                0x7E38_050E, // 2fb0 v_readfirstlane_b32 s28, v14
                0x7DA4_1C1C, // 2fb4 v_cmpx_eq_u32 exec, s28, v14
                0xF408_0F07, // 2fb8 s_load_dwordx4 s[60:63], s[14:15], s28
                0x3800_0000, // 2fbc
                0xBE9C_047E, // 2fc0 s_mov_b64 s[28:29], exec
                0xBEA0_047E, // 2fc4 s_mov_b64 s[32:33], exec
                0x7E48_050F, // 2fc8 v_readfirstlane_b32 s36, v15
                0x7DA4_1E24, // 2fcc v_cmpx_eq_u32 exec, s36, v15
                0xF40C_0D31, // 2fd0 s_load_dwordx8 s[52:59], s[98:99], s36
                0x4800_0000, // 2fd4
                0xBF8C_C07F, // 2fd8 s_waitcnt lgkmcnt(0)
                0xBF80_0000, // 2fdc s_nop 0x0000
                0xBF80_0000, // 2fe0 s_nop 0x0000
                0xBF80_0000, // 2fe4 s_nop 0x0000
                0xF080_010A, // 2fe8 image_sample v9, [v26,v27], s[52:59], s[60:63] dim:SQ_RSRC_IMG_2D
                0x01ED_091A, // 2fec
                0x0000_001B, // 2ff0
                0xBEA0_3A20, // 2ff4 s_andn2_wrexec_b64 s[32:33], s[32:33]
                0xBF89_FFF3, // 2ff8 s_cbranch_execnz label_2FC8
                0xBF80_0000, // 2ffc s_nop 0x0000
                0xBEFE_041C, // 3000 s_mov_b64 exec, s[28:29]
                0xBE98_3A18, // 3004 s_andn2_wrexec_b64 s[24:25], s[24:25]
                0xBF89_FFE9, // 3008 s_cbranch_execnz label_2FB0
                0xBEFE_0414, // 300c s_mov_b64 exec, s[20:21]
                0xF430_112A, // 3010 s_buffer_load_dwordx16 s[68:83], s[84:87], s88
                0xB000_0000, // 3014
                0x7E1C_021A, // 3018 v_mov_b32 v14, s26
                0xF430_0D2A, // 301c s_buffer_load_dwordx16 s[52:67], s[84:87], s92
                0xB800_0000, // 3020
                0xBE94_047E, // 3024 s_mov_b64 s[20:21], exec
                0xBE98_047E, // 3028 s_mov_b64 s[24:25], exec
                0x021C_1C16, // 302c v_cndmask_b32 v14, s22, v14, vcc
                0xD501_000E, // 3030 v_cndmask_b32 v14, v14, s30, s[2:3]
                0x0008_3D0E, // 3034
                0xD501_000E, // 3038 v_cndmask_b32 v14, v14, s34, s[4:5]
                0x0010_450E, // 303c
                0xBF8C_C07F, // 3040 s_waitcnt lgkmcnt(0)
                0x7E1E_024A, // 3044 v_mov_b32 v15, s74
                0xD501_000E, // 3048 v_cndmask_b32 v14, v14, s54, s[6:7]
                0x0018_6D0E, // 304c
                0x021E_1E46, // 3050 v_cndmask_b32 v15, s70, v15, vcc
                0xD501_000E, // 3054 v_cndmask_b32 v14, v14, s58, s[18:19]
                0x0048_750E, // 3058
                0xD501_000F, // 305c v_cndmask_b32 v15, v15, s78, s[2:3]
                0x0008_9D0F, // 3060
                0xD501_000E, // 3064 v_cndmask_b32 v14, v14, s62, s[12:13]
                0x0030_7D0E, // 3068
                0xD501_000F, // 306c v_cndmask_b32 v15, v15, s82, s[4:5]
                0x0010_A50F, // 3070
                0xD501_000E, // 3074 v_cndmask_b32 v14, v14, s66, s[16:17]
                0x0040_850E, // 3078
                0xD501_000F, // 307c v_cndmask_b32 v15, v15, s38, s[6:7]
                0x0018_4D0F, // 3080
                0xD501_000F, // 3084 v_cndmask_b32 v15, v15, s42, s[18:19]
                0x0048_550F, // 3088
                0xD501_000F, // 308c v_cndmask_b32 v15, v15, s46, s[12:13]
                0x0030_5D0F, // 3090
                0xD501_0010, // 3094 v_cndmask_b32 v16, v15, s50, s[16:17]
                0x0040_650F, // 3098
                0x341E_1C84, // 309c v_lshlrev_b32 v15, 4, v14
                0x3420_2085, // 30a0 v_lshlrev_b32 v16, 5, v16
                0xBF80_0000, // 30a4 s_nop 0x0000
                0x7E2C_050F, // 30a8 v_readfirstlane_b32 s22, v15
                0x7DA4_1E16, // 30ac v_cmpx_eq_u32 exec, s22, v15
                0xF408_1707, // 30b0 s_load_dwordx4 s[92:95], s[14:15], s22
                0x2C00_0000, // 30b4
                0xBE9C_047E, // 30b8 s_mov_b64 s[28:29], exec
                0xBEA0_047E, // 30bc s_mov_b64 s[32:33], exec
                0x7E2C_0510, // 30c0 v_readfirstlane_b32 s22, v16
                0x7DA4_2016, // 30c4 v_cmpx_eq_u32 exec, s22, v16
                0xF40C_1531, // 30c8 s_load_dwordx8 s[84:91], s[98:99], s22
                0x2C00_0000, // 30cc
                0xBF8C_C07F, // 30d0 s_waitcnt lgkmcnt(0)
                0xBF80_0000, // 30d4 s_nop 0x0000
                0xBF80_0000, // 30d8 s_nop 0x0000
                0xBF80_0000, // 30dc s_nop 0x0000
                0xF080_0108, // 30e0 image_sample v14, v[12:13], s[84:91], s[92:95] dim:SQ_RSRC_IMG_2D
                0x02F5_0E0C, // 30e4
                0xBEA0_3A20, // 30e8 s_andn2_wrexec_b64 s[32:33], s[32:33]
                0xBF89_FFF4, // 30ec s_cbranch_execnz label_30C0
                0xBEFE_041C, // 30f0 s_mov_b64 exec, s[28:29]
                0xBE98_3A18, // 30f4 s_andn2_wrexec_b64 s[24:25], s[24:25]
                0xBF89_FFEB, // 30f8 s_cbranch_execnz label_30A8
                0xBEFE_0414, // 30fc s_mov_b64 exec, s[20:21]
                0x7E18_021B, // 3100 v_mov_b32 v12, s27
                0x7E1A_024B, // 3104 v_mov_b32 v13, s75
                0xBEDE_0400, // 3108 s_mov_b64 s[94:95], s[0:1]
                0x0218_1817, // 310c v_cndmask_b32 v12, s23, v12, vcc
                0x021A_1A47, // 3110 v_cndmask_b32 v13, s71, v13, vcc
                0xD501_000C, // 3114 v_cndmask_b32 v12, v12, s31, s[2:3]
                0x0008_3F0C, // 3118
                0xD501_000D, // 311c v_cndmask_b32 v13, v13, s79, s[2:3]
                0x0008_9F0D, // 3120
                0xBE82_047E, // 3124 s_mov_b64 s[2:3], exec
                0xD501_000C, // 3128 v_cndmask_b32 v12, v12, s35, s[4:5]
                0x0010_470C, // 312c
                0xD501_000D, // 3130 v_cndmask_b32 v13, v13, s83, s[4:5]
                0x0010_A70D, // 3134
                0xD501_000C, // 3138 v_cndmask_b32 v12, v12, s55, s[6:7]
                0x0018_6F0C, // 313c
                0xD501_000D, // 3140 v_cndmask_b32 v13, v13, s39, s[6:7]
                0x0018_4F0D, // 3144
                0xD501_000C, // 3148 v_cndmask_b32 v12, v12, s59, s[18:19]
                0x0048_770C, // 314c
                0xD501_000D, // 3150 v_cndmask_b32 v13, v13, s43, s[18:19]
                0x0048_570D, // 3154
                0xD501_000C, // 3158 v_cndmask_b32 v12, v12, s63, s[12:13]
                0x0030_7F0C, // 315c
                0xD501_000D, // 3160 v_cndmask_b32 v13, v13, s47, s[12:13]
                0x0030_5F0D, // 3164
                0xBE8C_047E, // 3168 s_mov_b64 s[12:13], exec
                0xD501_000C, // 316c v_cndmask_b32 v12, v12, s67, s[16:17]
                0x0040_870C, // 3170
                0xD501_000F, // 3174 v_cndmask_b32 v15, v13, s51, s[16:17]
                0x0040_670D, // 3178
                0x341A_1884, // 317c v_lshlrev_b32 v13, 4, v12
                0x341E_1E85, // 3180 v_lshlrev_b32 v15, 5, v15
                0xD760_003B, // 3184 v_readlane_b32 s59, v56, 5 (3 in the title's code)
                0x0001_0B38, // 3188
        ],
    },
    // CS_TV_Tiled (transmission volumetrics for water): thread groups of 8x8, one console
    // wave; v0, v1 the thread's x and y in the tile. The lanes taken out of EXEC on the way in
    // (outside the image at 0x94; the dry pixels at 0x128, by the test of the two gathers at
    // 0x118 with s6, which store nothing; and at 0x1f0 the lanes whose four texels picked at
    // 0x130-0x148 are all zero, which have stored their defaults at 0x1d4-0x1e4) are never put
    // back but for the wave sums of 0x570-0x6f0, which touch no LDS; each of those
    // `s_cbranch_execz` goes to the `s_endpgm` at 0x3834. So
    // from 0x1f0 (`s_andn2_b64 exec`) EXEC holds the tile's water lanes, or a part of them, at
    // every LDS access below. The tile's shared words: at 0x21c-0x238 thread 0 alone
    // (`v_or_b32 v19, v1, v0`, `v_cmpx_eq_u32 exec, 0, v19` at 0x224, EXEC put back from
    // s[10:11] at 0x238) writes LDS[0] = 0 and LDS[4] = -1 (`ds_write2_b32` at 0x230): the
    // identities of the `ds_max_u32` into LDS[0] at 0x440 and the `ds_min_u32` into LDS[4] at
    // 0x408, whose values are the f16 of a depth over the lane's y and x bytes (0x39c,
    // 0x3ec-0x3fc, 0x434-0x43c). The `ds_read2_b32` at 0x4c4 reads both words back, and
    // 0x4fc-0x530 pick the max lane and the min lane by those coordinate bytes. Nothing else
    // in the program touches LDS.
    //
    // When thread 0 of a tile is a dry pixel and other lanes are water, nothing writes the two
    // words: the min, the max and the two lanes picked from them come from whatever the memory
    // held, which on the host is undefined (a group's shared memory starts with no value). The
    // replacement is the `v_cmpx` at 0x224, so that every water lane writes the same two
    // constants to the same two dwords: the title's initial values in every tile that goes on
    // to use them, since EXEC at 0x408, 0x440 and 0x4c4 is a part of EXEC at 0x230. Nothing
    // between 0x224 and 0x238 reads EXEC but the store, v19 and v20 are written again at 0x24c
    // and 0x254 before any read, and the `v_cmpx` writes no other register. Where thread 0 is
    // water the words get the values they got before. On the console the code is as valid and
    // gives the same words.
    // The program 5dc3b25986622949 (the first 16 hex digits of its container's BLAKE3).
    Code {
        len: 14528,
        fnv: 0xdd96_a4a9_16a1_62b7,
        from: 0x224,
        to: 0x228,
        every_host: true,
        words: &[
            0xBF80_0000, // 224 s_nop 0 (v_cmpx_eq_u32 exec, 0, v19 in the title's code)
        ],
    },
    // TV_Tiled_LocalLights 6f225b641c5b0708: the same tile and the same words as
    // CS_TV_Tiled 5dc3b25986622949 above. EXEC holds the water lanes from 0x200
    // (`s_andn2_b64 exec`; the lanes taken out on the way in are put back only for the wave
    // sums of 0x580-0x700, which touch no LDS, and their `s_cbranch_execz` go to the
    // `s_endpgm` at 0x5794); thread 0 alone (`v_cmpx_eq_u32 exec, 0, v19` at 0x238, EXEC put
    // back at 0x24c) writes LDS[0] = 0 and LDS[4] = -1 (0x244); `ds_min_u32` at 0x41c,
    // `ds_max_u32` at 0x454, `ds_read2_b32` at 0x4e4, the lanes picked by the coordinate bytes
    // from 0x520. The replacement is the `v_cmpx` at 0x238, for the same reason; v19 and v20
    // are written again at 0x260 and 0x268.
    Code {
        len: 22592,
        fnv: 0x8ea4_3934_218a_8a8f,
        from: 0x238,
        to: 0x23c,
        every_host: true,
        words: &[
            0xBF80_0000, // 238 s_nop 0 (v_cmpx_eq_u32 exec, 0, v19 in the title's code)
        ],
    },
    // TV_Tiled_LocalLights 6f225b641c5b0708 again (a second stretch of the same code): the loop
    // over the light bits of one word, 0x3038-0x48bc, inside the loop over the words
    // 0x2f50-0x48c4 ([`WHOLE`]). On entry s0 is the word's bits in range (0x301c: the
    // exchanged first-lane read at 0x3018 ANDed with the wave OR at 0x2fe4), and the compiler
    // carries the bits still to visit through a VGPR: `v_mov_b32 v105, s0` (0x3030) or
    // `v_mov_b32 v105, s6` (0x3038, s6 = s89 ^ s88 from 0x48b4) and back with
    // `v_readfirstlane_b32 s88, v105` (0x3040). The loop ends when one bit is left
    // (`s_cmp_eq_u32 s88, s89`, 0x48b8; s89 = 1 << ff1(s88), 0x3048-0x3050), after at most 32
    // rounds. EXEC at 0x3030 and 0x3038 is the lanes of the region at 0x2ea4 (none taken out
    // until 0x3058; 0x48b0 puts back EXEC of 0x3044), never empty there, so the console's s88
    // is s0, then s6: scalars of the wave. On a host of 32-lane waves the read at 0x3040 stands
    // where not every lane runs and is the host wave's own first lane; a host wave with no lane
    // of the region (the other one has them, or the region's lanes skip at 0x3028 when s0 is 0
    // while the others go round) reads a thread whose v105 the v_movs never wrote. Its s88
    // then never changes, and unless that stale number has one bit set the loop goes to the
    // iteration limit and the wave leaves the program before its stores at 0x5774-0x578c.
    // The replacement moves the scalar itself: s_mov_b32 s88, s0 and s88, s6 in place of the
    // two v_movs, and no read at 0x3040. v105 is written again at 0x3054 under the same EXEC
    // before any other read (0x3058; 0x4880 on), so no lane's v105 changes for anything that
    // reads it. On the console the code gives the same s88.
    Code {
        len: 22592,
        fnv: 0x8ea4_3934_218a_8a8f,
        from: 0x3030,
        to: 0x3044,
        every_host: false,
        words: &[
            0xBED8_0300, // 3030 s_mov_b32 s88, s0 (v_mov_b32 v105, s0 in the title's code)
            0xBF82_0002, // 3034 s_branch 2 (to 0x3040, as in the title's code)
            0xBED8_0306, // 3038 s_mov_b32 s88, s6 (v_mov_b32 v105, s6)
            // 303c s_nop 0; 3040 s_nop 0 (v_readfirstlane_b32 s88, v105)
        ],
    },
    // CS_TransmissionVolumetrics 6871d6e4b3ac9a10, the transmission volumetrics for water
    // run over the whole half-size image (8x8 groups, one console wave, group ids x and y
    // from s7 and s8), where CS_TV_Tiled 5dc3b25986622949 runs over a tile list: the title
    // dispatches it directly at ceil(W/8) x ceil(H/8) of the half-size image (140x79 at a
    // render size of 2227x1252). Each lane gathers two depths at 0xc0
    // and 0xc8: table +0x160 (the water depth) and +0x100 (a 1x1 fallback texture in the
    // runs looked at). At 0x100 the lanes whose first gather is all zero branch to 0x108; of them those
    // whose second is all zero too store their defaults at 0x178-0x180 and leave, the rest
    // run the first copy of the body (0x194 to 0x587c); the other lanes, those with water,
    // run the second copy (from 0x5880, EXEC from `s_andn2_b64 exec, s[80:81]`). The two
    // copies are the same code. Each begins as CS_TV_Tiled's tile does: thread 0 alone
    // (`v_or_b32 v20, v1, v0`, `v_cmpx_eq_u32 exec, 0, v20`, EXEC put back from s[14:15]
    // after the store) writes LDS[0] = 0 and LDS[4] = -1 (`ds_write2_b32`, 0x1cc and
    // 0x58c4), the identities of the `ds_min_u32` into LDS[4] (0x3c0, 0x5ac0) and the
    // `ds_max_u32` into LDS[0] (0x414, 0x5b18), and the `ds_read2_b32` (0x4b4, 0x5ba8)
    // reads both back to pick the group's min and max lanes. Nothing else touches LDS.
    //
    // A group whose thread 0 is a dry pixel and whose other lanes are water runs the second
    // copy with nothing having written the two words: the min, the max and the lanes picked
    // come from undefined memory, and the group's texels of the transmission data are
    // wrong (CS_Transmission cad2edef5ecea3ba then finds no weight at its taps and writes
    // black 16x16 blocks of render pixels along the waterline). The replacement is each
    // `v_cmpx`, as for CS_TV_Tiled: every lane of the copy writes the same two constants
    // to the same two dwords before its `ds_min`/`ds_max`, since EXEC at those is a part of
    // EXEC at the store. The first copy has no lanes where the second gather reads a zero
    // texture, so no group runs both copies and inherits words from the other; where thread
    // 0 runs the copy the words are those it wrote before. v19 and v20 are written again
    // before any read (0x1d8 and 0x1e0; 0x5934 and 0x5a88), the `v_cmpx` writes no other
    // register, and nothing between it and the EXEC restore reads EXEC but the store.
    Code {
        len: 44800,
        fnv: 0x19f9_5310_bb6c_3a94,
        from: 0x1c0,
        to: 0x1c4,
        every_host: true,
        words: &[
            0xBF80_0000, // 1c0 s_nop 0 (v_cmpx_eq_u32 exec, 0, v20 in the title's code)
        ],
    },
    // CS_TransmissionVolumetrics 6871d6e4b3ac9a10 again: the second copy's thread 0 store.
    Code {
        len: 44800,
        fnv: 0x19f9_5310_bb6c_3a94,
        from: 0x58b8,
        to: 0x58bc,
        every_host: true,
        words: &[
            0xBF80_0000, // 58b8 s_nop 0 (v_cmpx_eq_u32 exec, 0, v20 in the title's code)
        ],
    },
    // CS_TransmissionVolumetrics_VolumePortalsOnly a10179ab7eda0dc3: the same program with
    // the same two copies and the same words (first copy `v_cmpx_eq_u32 exec, 0, v19` at
    // 0x1c0 before the `ds_write2_b32` at 0x1cc, v19 and v20 written again at 0x1e0 and
    // 0x1e8; second copy from 0x5714, the `v_cmpx` at 0x5728 before the store at 0x5734, v19
    // and v20 written again at 0x5748 and 0x57b8). The replacement is each `v_cmpx`, for the
    // same reason.
    Code {
        len: 44032,
        fnv: 0x3167_8bb5_96b1_579e,
        from: 0x1c0,
        to: 0x1c4,
        every_host: true,
        words: &[
            0xBF80_0000, // 1c0 s_nop 0 (v_cmpx_eq_u32 exec, 0, v19 in the title's code)
        ],
    },
    Code {
        len: 44032,
        fnv: 0x3167_8bb5_96b1_579e,
        from: 0x5728,
        to: 0x572c,
        every_host: true,
        words: &[
            0xBF80_0000, // 5728 s_nop 0 (v_cmpx_eq_u32 exec, 0, v19 in the title's code)
        ],
    },
    // VS_WaterResolveTiled_Variant 24abbd85477b8da6, the vertex program of the four water surface
    // draws (PS_ResolveDeferred_0..3): six vertices for each 128x128 block of the screen, the
    // block the vertex number / 6, two triangles that cover it. The corner comes from bits 1
    // and 0 of the vertex number, after `v_cndmask_b32 v0, v0, v7, vcc` at 0x1d8 adds 2 to it
    // (v7 = v0 + 2 at 0x1a4) for the vertices whose place in the block, v3 = v0 - 6 * block at
    // 0x1c8, is above 2 (`v_cmp_lt_u32 vcc, 2, v3` at 0x1cc): places 0..5 take the corners of
    // vertex numbers 0, 1, 2, 5, 6, 7 of the block's start, and the two triangles cover the
    // block. The translation rebuilds vcc at 0x1cc from the mask tests whose results vcc held
    // before (a chain of i1 selects over the block masks' bits and the user data flags, which
    // reduces to the compare wherever a lane reaches it), and the host runs it as if the compare
    // were false: in PIX's vertex outputs of a capture (frame at 2304x1296, the first of the four
    // draws, 1188 vertices) places 3..5 take the corners of numbers 3, 4, 5, the second triangle
    // of each block crosses the first, and half-blocks along a diagonal are never covered: the
    // water's stencil and colour have diamond and rectangle holes there.
    //
    // The replacement computes the same number without vcc: v3 = ((place + 1) >> 1) & 2 (2 for
    // places 3, 4, 5, 0 for 0, 1, 2) added to v0, with 6 * block as one `v_mul_u32_u24` (the
    // block is below 2^24) in place of the shift and `v_lshl_add_u32`, so that the stretch keeps
    // its length. The other instructions are the title's, in its order but the block product
    // before the second `v_rcp_f32` that reuses v4. vcc and v7 are read nowhere after 0x1d8, and
    // v3 and v4 are written again before any other read (0x1dc and 0x1d0).
    Code {
        len: 704,
        fnv: 0x38bf_6bf8_a176_2414,
        from: 0x1a4,
        to: 0x1dc,
        every_host: true,
        words: &[
            0x7E0A_540F, // 1a4 v_rcp_f32 v5, s15 (the title's at 0x1a8)
            0x7E02_0D01, // 1a8 v_cvt_f32_u32 v1, v1 (0x1ac)
            0x7E04_0D02, // 1ac v_cvt_f32_u32 v2, v2 (0x1b0)
            0x2C06_0682, // 1b0 v_lshrrev_b32 v3, 2, v3 (0x1b4): the block
            0x1608_0686, // 1b4 v_mul_u32_u24 v4, 6, v3 (0x1b8 and 0x1bc: 6 * block)
            0x4C06_0900, // 1b8 v_sub_nc_u32 v3, v0, v4 (0x1c8: the place in the block)
            0x7E08_540E, // 1bc v_rcp_f32 v4, s14 (0x1c4)
            0x4A06_0681, // 1c0 v_add_nc_u32 v3, 1, v3
            0x2C06_0681, // 1c4 v_lshrrev_b32 v3, 1, v3
            0x3606_0682, // 1c8 v_and_b32 v3, 2, v3
            0x4A00_0700, // 1cc v_add_nc_u32 v0, v0, v3 (0x1d8, without vcc and v7)
            0x0E08_08FF, // 1d0 v_mul_legacy_f32 v4, lit(0x43800000), v4 (0x1d0)
            0x4380_0000, // 1d4
            // 1d8 s_nop 0
        ],
    },
    // The shadow-mask atlas of the ray-traced local shadows' constant-cost path (issue #2806):
    // 8x8 tiles of bytes that the tiled lighting (TL_PS_*, e.g. 1cd9bc634417a981) reads as a
    // plain visibility, byte / 255 (or two 4-bit ones), and that the passes of that path write
    // as `min(class, 3) << 6 | round(63 sqrt(v))` and read back the same way. A fully shadowed
    // pixel (class 3, value 0: 0xC0) is then lit at 192/255, so in tiles with an atlas block the
    // shadow is lost and only the tiles whose table entry is 0 stay dark: the 16x16 screen-pixel
    // blocks around local lights at `rt_local_shadows` medium and above. The layer's layout is
    // `round(63 sqrt(v)) << 2 | min(class, 3)`, which the lighting reads to within 3/255 of
    // sqrt(v), and every writer and reader of the atlas takes it: the seven replacements of the
    // path (shaders/replace: 96ccb14ef981fd85, 0e64f14fae060d04, 002e93a6cc2aa355,
    // 07c93bfb77fecebb, dbdbf36298727135, b1eb5db361c10621, c07823591d4c66c0) and the two
    // translated programs below. Found by the instructions the layout is made of, in every
    // compute program the title built in a run at that setting: the store
    // `v_fma_f32 x, 63.0, sqrt, 0.5` / `v_min_u32 c, 3, k` / `v_lshl_or_b32 d, c, 6, x` (those
    // eight programs and no other) and the read `v_and_b32 v, 63, b` / `v_bfe_u32 b, b, 6, 2`
    // (the seven replaced ones). Two translated programs also store `round(63 sqrt(v))` alone,
    // class 0 (below): e6ac855a4cddb16d beside its encoded store, and eb9a057a81d18c42 only.
    // Every `v_fma_f32 x, 63.0, y, 0.5` of a `v_sqrt_f32` result among those programs is in one
    // of these nine.
    //
    // eb9a057a81d18c42, CS_TraceShadowRays_ScreenSpaceOnlyFullRes: it binds the atlas at table 1
    // +0x160 and its twin at +0x140 (`s_load_dwordx8` at 0x63f0 and 0x6344) and stores into both,
    // at 0x6404 and 0x6410, `v[5:8]`: v5 = `v_cvt_u32_f32` of `v_fma_f32 v5, 63.0, sqrt, 0.5`
    // (0x60d0-0x60ec), copied to v6..v8 (0x63b8-0x63d0) and not written in between. That is
    // `round(63 sqrt(v))` with class 0, the console's layout with no class bits; in the layer's it
    // is that value << 2. The stretch 0x60d8..0x60f0 makes room for the shift: of its two
    // `s_mov_b64 .., exec` (0x60d8 into s[36:37], 0x60dc into s[6:7]), which save the same exec,
    // the second goes, and its one read, `s_mov_b64 exec, s[6:7]` at 0x6318, reads s[36:37],
    // which nothing writes after 0x60d8 (its one other read is `s_bcnt1_i32_b64` at 0x61dc).
    // Every path to the stores runs 0x60d8..0x60f0, and nothing branches into it.
    Code {
        len: 29632,
        fnv: 0x40c3_10aa_bce1_82f4,
        from: 0x60d8,
        to: 0x60f0,
        every_host: true,
        words: &[
            0xBEA4_047E, // 60d8 s_mov_b64 s[36:37], exec (the title's)
            0xD54B_0005, // 60dc v_fma_f32 v5, 63.0, v5, 0.5 (the title's at 0x60e0)
            0x03C2_0AFF,
            0x427C_0000,
            0x7E0A_0F05, // 60e8 v_cvt_u32_f32 v5, v5 (0x60ec)
            0x340A_0A82, // 60ec v_lshlrev_b32 v5, 2, v5: the layer's layout, class 0
        ],
    },
    Code {
        len: 29632,
        fnv: 0x40c3_10aa_bce1_82f4,
        from: 0x6318,
        to: 0x631c,
        every_host: true,
        words: &[
            0xBEFE_0424, // 6318 s_mov_b64 exec, s[36:37] (s[6:7] in the title's code)
        ],
    },
    // e6ac855a4cddb16d, CS_TraceShadowRays_ScreenSpaceOnlyCheckerboard (it reads the atlas
    // nowhere). It stores two values into the atlas and its twin (table 1 +0x160 and +0x140, at
    // 0x70a8-0x70c4), one for each pixel of a checkerboard pair, chosen by `v_cndmask_b32` at
    // 0x7078 and 0x7084: the lane's own, v5 = `v_cvt_u32_f32` of `v_fma_f32 v9, 63.0, sqrt, 0.5`
    // (0x6ccc-0x6cec), class 0; and the other pixel's, v6 at 0x704c, either a neighbour's v5
    // (`quad_perm` copies at 0x6f5c, 0x6f64, 0x6f9c) or `min(class, 3) << 6 | value` made at
    // 0x6f94. The layer's layout takes both: v5 is shifted where it is made, so its copies are
    // too, and the store at 0x6f94 puts the value above the class. Room for the shift: the
    // title's three words there are `s_and_b32 s0, s80, exec_lo` (0x6cd4, 0x87007E50),
    // `s_mov_b32 s36, exec_lo` (0x6cd8, 0xBEA4037E) and `s_and_b32 s39, exec_lo, s0` (0x6cdc,
    // 0x8727007E). s0's reaching definition at 0x6cdc is the first of them (nothing between
    // writes s0, s80 or exec_lo), so s39 = exec_lo & (s80 & exec_lo) = s80 & exec_lo, and SCC,
    // which `s_and_b32` sets to s39 != 0 and `s_mov_b32` leaves, is the same. s0 is read nowhere
    // else before it is written again (0x6d4c on the path through 0x6cf8, 0x6f40 on the path
    // that branches to 0x6f1c; nothing branches into 0x6cd4..0x6cf0), so the two `s_and_b32`
    // become one, `s_and_b32 s39, s80, exec_lo`.
    Code {
        len: 32896,
        fnv: 0x342a_9848_c7dc_1377,
        from: 0x6cd4,
        to: 0x6cf0,
        every_host: true,
        words: &[
            0x8727_7E50, // 6cd4 s_and_b32 s39, s80, exec_lo (0x6cd4 and 0x6cdc)
            0xBEA4_037E, // 6cd8 s_mov_b32 s36, exec_lo (the title's)
            0xD54B_0009, // 6cdc v_fma_f32 v9, 63.0, v9, 0.5 (the title's at 0x6ce0)
            0x03C2_12FF,
            0x427C_0000,
            0x7E0A_0F09, // 6ce8 v_cvt_u32_f32 v5, v9 (0x6cec)
            0x340A_0A82, // 6cec v_lshlrev_b32 v5, 2, v5: the layer's layout, class 0
        ],
    },
    Code {
        len: 32896,
        fnv: 0x342a_9848_c7dc_1377,
        from: 0x6f94,
        to: 0x6f9c,
        every_host: true,
        words: &[
            0xD76F_0006, // 6f94 v_lshl_or_b32 v6, v6, 2, v7 (v6, v7, 6, v6)
            0x041D_0506,
        ],
    },
    // RDNA waterfall desync: a post-discard s_wqm_b64 makes the shader fall back to
    // a divergent wave-ballot retry loop, which stalls RDNA and ends in a TDR device
    // removal. Ported from SousaTrashBin/larp PR #3 (legs7, from DexterZoo's hotfix),
    // tested there on an RX 7900 XT with a Ryzen 7 9800X3D: 2h+ with no removals.
    Code {
        len: 3648,
        fnv: 0x7d9c_5006_8ad4_8719,
        from: 0x45c,
        to: 0x460,
        every_host: true,
        words: &[0xBF80_0000], // distant tree foliage 64ea0f3428db6a24: the broken 3x3x3 volume-grid wave lookup, NOPed (foliage still drawn)
    },
    Code {
        len: 4480,
        fnv: 0x0114_740c_fc2b_567d,
        from: 0x3a8,
        to: 0x3ac,
        every_host: true,
        words: &[0xBE84_042C], // 59b1ba494f18c894: s_wqm_b64 -> s_mov_b64 s[4:5], s[18:19]
    },
    Code {
        len: 4608,
        fnv: 0xc6c7_88c4_a9e3_a691,
        from: 0x3b0,
        to: 0x3b4,
        every_host: true,
        words: &[0xBE84_0434], // b8ca32a6899b87fb: s_wqm_b64 -> s_mov_b64 s[4:5], s[52:53]
    },
    Code {
        len: 704,
        fnv: 0x8178_daec_e870_9510,
        from: 0xb8,
        to: 0xbc,
        every_host: true,
        words: &[0xBE84_0412], // alpha-test waterfall loop: s_wqm_b64 -> s_mov_b64
    },
    Code {
        len: 704,
        fnv: 0xc9d2_4a5a_5c85_98ef,
        from: 0xb8,
        to: 0xbc,
        every_host: true,
        words: &[0xBE84_0412], // alpha-test waterfall loop: s_wqm_b64 -> s_mov_b64
    },
    Code {
        len: 704,
        fnv: 0xc421_1369_06ab_23a6,
        from: 0xb8,
        to: 0xbc,
        every_host: true,
        words: &[0xBE84_0412], // alpha-test waterfall loop: s_wqm_b64 -> s_mov_b64
    },
    Code {
        len: 704,
        fnv: 0xcac3_dcb5_72d2_2887,
        from: 0xb8,
        to: 0xbc,
        every_host: true,
        words: &[0xBE84_0412], // alpha-test waterfall loop: s_wqm_b64 -> s_mov_b64
    },
    Code {
        len: 704,
        fnv: 0x09b9_6427_96cf_ca0d,
        from: 0xb8,
        to: 0xbc,
        every_host: true,
        words: &[0xBE84_0412], // alpha-test waterfall loop: s_wqm_b64 -> s_mov_b64
    },
    Code {
        len: 704,
        fnv: 0xf03b_a4a1_8547_360b,
        from: 0xb8,
        to: 0xbc,
        every_host: true,
        words: &[0xBE84_0412], // alpha-test waterfall loop: s_wqm_b64 -> s_mov_b64
    },
    Code {
        len: 704,
        fnv: 0x96d0_67f8_e62b_15c4,
        from: 0xb8,
        to: 0xbc,
        every_host: true,
        words: &[0xBE84_0412], // alpha-test waterfall loop: s_wqm_b64 -> s_mov_b64
    },
    Code {
        len: 704,
        fnv: 0x04c7_cfc0_2141_b8d2,
        from: 0xb8,
        to: 0xbc,
        every_host: true,
        words: &[0xBE84_0412], // alpha-test waterfall loop: s_wqm_b64 -> s_mov_b64
    },
    Code {
        len: 704,
        fnv: 0x5384_347a_cd4c_ebe7,
        from: 0xb8,
        to: 0xbc,
        every_host: true,
        words: &[0xBE84_0412], // alpha-test waterfall loop: s_wqm_b64 -> s_mov_b64
    },
    Code {
        len: 704,
        fnv: 0xfa54_eff5_6f91_4630,
        from: 0xb8,
        to: 0xbc,
        every_host: true,
        words: &[0xBE84_0412], // alpha-test waterfall loop: s_wqm_b64 -> s_mov_b64
    },
    Code {
        len: 704,
        fnv: 0xe074_044a_5642_415b,
        from: 0xb8,
        to: 0xbc,
        every_host: true,
        words: &[0xBE84_0412], // alpha-test waterfall loop: s_wqm_b64 -> s_mov_b64
    },
    Code {
        len: 704,
        fnv: 0xf2fb_c109_1b19_abc3,
        from: 0xb8,
        to: 0xbc,
        every_host: true,
        words: &[0xBE84_0412], // alpha-test waterfall loop: s_wqm_b64 -> s_mov_b64
    },
    Code {
        len: 4096,
        fnv: 0xb705_4dc3_fbda_ced8,
        from: 0x178,
        to: 0x17c,
        every_host: true,
        words: &[0xBE8E_040A], // 89e9ab1395b5d1c9 offset 1: s_wqm_b64 -> s_mov_b64
    },
    Code {
        len: 4096,
        fnv: 0xb705_4dc3_fbda_ced8,
        from: 0x474,
        to: 0x478,
        every_host: true,
        words: &[0xBE8E_040A], // 89e9ab1395b5d1c9 offset 2
    },
    Code {
        len: 4096,
        fnv: 0xb705_4dc3_fbda_ced8,
        from: 0x47c,
        to: 0x480,
        every_host: true,
        words: &[0xBE8E_040A], // 89e9ab1395b5d1c9 offset 3
    },
    Code {
        len: 4096,
        fnv: 0xb705_4dc3_fbda_ced8,
        from: 0x634,
        to: 0x638,
        every_host: true,
        words: &[0xBE84_040A], // 89e9ab1395b5d1c9 offset 4
    },
    // --- RDNA waterfall / GPU-hang instruction patches from jaxe v2026.12.10.1 ---
    // DexterZoo's hotfixes as jaxe carries them: the post-discard s_wqm_b64 and NOPed
    // volume-grid lookup that stall RDNA and end in a TDR device removal. jaxe: 318 more
    // pixel shaders, one of which hung an RX 7900 XT after 73 minutes. Each entry is
    // matched by (len, fnv) before its offset is touched: a program this build never sees
    // is inert, and every program it does see is patched exactly as jaxe patches it.
    Code { len: 30976, fnv: 0x7bc2_c7b7_a7c6_8ad2, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_043C] },
    Code { len: 30976, fnv: 0x7bc2_c7b7_a7c6_8ad2, from: 0x1f8, to: 0x1fc, every_host: true, words: &[0xBE82_043C] },
    Code { len: 30976, fnv: 0x7bc2_c7b7_a7c6_8ad2, from: 0x200, to: 0x204, every_host: true, words: &[0xBE82_043C] },
    Code { len: 30976, fnv: 0x7bc2_c7b7_a7c6_8ad2, from: 0x300, to: 0x304, every_host: true, words: &[0xBE82_043C] },
    Code { len: 30976, fnv: 0x7bc2_c7b7_a7c6_8ad2, from: 0x308, to: 0x30c, every_host: true, words: &[0xBE82_043C] },
    Code { len: 30976, fnv: 0x7bc2_c7b7_a7c6_8ad2, from: 0x37ac, to: 0x37b0, every_host: true, words: &[0xBE84_043C] },
    Code { len: 30976, fnv: 0x7bc2_c7b7_a7c6_8ad2, from: 0x37b4, to: 0x37b8, every_host: true, words: &[0xBE84_043C] },
    Code { len: 30976, fnv: 0xc20b_d255_b369_3626, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_043C] },
    Code { len: 30976, fnv: 0xc20b_d255_b369_3626, from: 0x1f8, to: 0x1fc, every_host: true, words: &[0xBE82_043C] },
    Code { len: 30976, fnv: 0xc20b_d255_b369_3626, from: 0x200, to: 0x204, every_host: true, words: &[0xBE82_043C] },
    Code { len: 30976, fnv: 0xc20b_d255_b369_3626, from: 0x300, to: 0x304, every_host: true, words: &[0xBE82_043C] },
    Code { len: 30976, fnv: 0xc20b_d255_b369_3626, from: 0x308, to: 0x30c, every_host: true, words: &[0xBE82_043C] },
    Code { len: 30976, fnv: 0xc20b_d255_b369_3626, from: 0x37ac, to: 0x37b0, every_host: true, words: &[0xBE84_043C] },
    Code { len: 30976, fnv: 0xc20b_d255_b369_3626, from: 0x37b4, to: 0x37b8, every_host: true, words: &[0xBE84_043C] },
    Code { len: 30400, fnv: 0x4dfd_efd7_fa34_d7a1, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_0440] },
    Code { len: 30400, fnv: 0x4dfd_efd7_fa34_d7a1, from: 0x1fc, to: 0x200, every_host: true, words: &[0xBE82_0440] },
    Code { len: 30400, fnv: 0x4dfd_efd7_fa34_d7a1, from: 0x204, to: 0x208, every_host: true, words: &[0xBE82_0440] },
    Code { len: 30400, fnv: 0x4dfd_efd7_fa34_d7a1, from: 0x308, to: 0x30c, every_host: true, words: &[0xBE82_0440] },
    Code { len: 30400, fnv: 0x4dfd_efd7_fa34_d7a1, from: 0x310, to: 0x314, every_host: true, words: &[0xBE82_0440] },
    Code { len: 30400, fnv: 0x4dfd_efd7_fa34_d7a1, from: 0x3364, to: 0x3368, every_host: true, words: &[0xBE82_0440] },
    Code { len: 30400, fnv: 0x4dfd_efd7_fa34_d7a1, from: 0x336c, to: 0x3370, every_host: true, words: &[0xBE82_0440] },
    Code { len: 30400, fnv: 0x018c_2bdb_d63b_3a85, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_0440] },
    Code { len: 30400, fnv: 0x018c_2bdb_d63b_3a85, from: 0x1fc, to: 0x200, every_host: true, words: &[0xBE82_0440] },
    Code { len: 30400, fnv: 0x018c_2bdb_d63b_3a85, from: 0x204, to: 0x208, every_host: true, words: &[0xBE82_0440] },
    Code { len: 30400, fnv: 0x018c_2bdb_d63b_3a85, from: 0x308, to: 0x30c, every_host: true, words: &[0xBE82_0440] },
    Code { len: 30400, fnv: 0x018c_2bdb_d63b_3a85, from: 0x310, to: 0x314, every_host: true, words: &[0xBE82_0440] },
    Code { len: 30400, fnv: 0x018c_2bdb_d63b_3a85, from: 0x3364, to: 0x3368, every_host: true, words: &[0xBE82_0440] },
    Code { len: 30400, fnv: 0x018c_2bdb_d63b_3a85, from: 0x336c, to: 0x3370, every_host: true, words: &[0xBE82_0440] },
    Code { len: 30784, fnv: 0x921b_36e9_6822_f4b3, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_043C] },
    Code { len: 30784, fnv: 0x921b_36e9_6822_f4b3, from: 0x1f8, to: 0x1fc, every_host: true, words: &[0xBE82_043C] },
    Code { len: 30784, fnv: 0x921b_36e9_6822_f4b3, from: 0x200, to: 0x204, every_host: true, words: &[0xBE82_043C] },
    Code { len: 30784, fnv: 0x921b_36e9_6822_f4b3, from: 0x300, to: 0x304, every_host: true, words: &[0xBE82_043C] },
    Code { len: 30784, fnv: 0x921b_36e9_6822_f4b3, from: 0x308, to: 0x30c, every_host: true, words: &[0xBE82_043C] },
    Code { len: 30784, fnv: 0x921b_36e9_6822_f4b3, from: 0x36ec, to: 0x36f0, every_host: true, words: &[0xBE84_043C] },
    Code { len: 30784, fnv: 0x921b_36e9_6822_f4b3, from: 0x36f4, to: 0x36f8, every_host: true, words: &[0xBE84_043C] },
    Code { len: 30784, fnv: 0xbef6_e668_5b52_094c, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_043C] },
    Code { len: 30784, fnv: 0xbef6_e668_5b52_094c, from: 0x1f8, to: 0x1fc, every_host: true, words: &[0xBE82_043C] },
    Code { len: 30784, fnv: 0xbef6_e668_5b52_094c, from: 0x200, to: 0x204, every_host: true, words: &[0xBE82_043C] },
    Code { len: 30784, fnv: 0xbef6_e668_5b52_094c, from: 0x300, to: 0x304, every_host: true, words: &[0xBE82_043C] },
    Code { len: 30784, fnv: 0xbef6_e668_5b52_094c, from: 0x308, to: 0x30c, every_host: true, words: &[0xBE82_043C] },
    Code { len: 30784, fnv: 0xbef6_e668_5b52_094c, from: 0x36ec, to: 0x36f0, every_host: true, words: &[0xBE84_043C] },
    Code { len: 30784, fnv: 0xbef6_e668_5b52_094c, from: 0x36f4, to: 0x36f8, every_host: true, words: &[0xBE84_043C] },
    Code { len: 30976, fnv: 0x92fa_d1a6_da76_8ac0, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_043C] },
    Code { len: 30976, fnv: 0x92fa_d1a6_da76_8ac0, from: 0x1fc, to: 0x200, every_host: true, words: &[0xBE82_043C] },
    Code { len: 30976, fnv: 0x92fa_d1a6_da76_8ac0, from: 0x204, to: 0x208, every_host: true, words: &[0xBE82_043C] },
    Code { len: 30976, fnv: 0x92fa_d1a6_da76_8ac0, from: 0x308, to: 0x30c, every_host: true, words: &[0xBE82_043C] },
    Code { len: 30976, fnv: 0x92fa_d1a6_da76_8ac0, from: 0x310, to: 0x314, every_host: true, words: &[0xBE82_043C] },
    Code { len: 30976, fnv: 0x92fa_d1a6_da76_8ac0, from: 0x35a4, to: 0x35a8, every_host: true, words: &[0xBE82_043C] },
    Code { len: 30976, fnv: 0x92fa_d1a6_da76_8ac0, from: 0x35ac, to: 0x35b0, every_host: true, words: &[0xBE82_043C] },
    Code { len: 30976, fnv: 0x5e3e_8edb_44ef_8068, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_043C] },
    Code { len: 30976, fnv: 0x5e3e_8edb_44ef_8068, from: 0x1fc, to: 0x200, every_host: true, words: &[0xBE82_043C] },
    Code { len: 30976, fnv: 0x5e3e_8edb_44ef_8068, from: 0x204, to: 0x208, every_host: true, words: &[0xBE82_043C] },
    Code { len: 30976, fnv: 0x5e3e_8edb_44ef_8068, from: 0x308, to: 0x30c, every_host: true, words: &[0xBE82_043C] },
    Code { len: 30976, fnv: 0x5e3e_8edb_44ef_8068, from: 0x310, to: 0x314, every_host: true, words: &[0xBE82_043C] },
    Code { len: 30976, fnv: 0x5e3e_8edb_44ef_8068, from: 0x35a4, to: 0x35a8, every_host: true, words: &[0xBE82_043C] },
    Code { len: 30976, fnv: 0x5e3e_8edb_44ef_8068, from: 0x35ac, to: 0x35b0, every_host: true, words: &[0xBE82_043C] },
    Code { len: 31104, fnv: 0x2084_7661_feed_8a31, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_0440] },
    Code { len: 31104, fnv: 0x2084_7661_feed_8a31, from: 0x1fc, to: 0x200, every_host: true, words: &[0xBE82_0440] },
    Code { len: 31104, fnv: 0x2084_7661_feed_8a31, from: 0x204, to: 0x208, every_host: true, words: &[0xBE82_0440] },
    Code { len: 31104, fnv: 0x2084_7661_feed_8a31, from: 0x308, to: 0x30c, every_host: true, words: &[0xBE82_0440] },
    Code { len: 31104, fnv: 0x2084_7661_feed_8a31, from: 0x310, to: 0x314, every_host: true, words: &[0xBE82_0440] },
    Code { len: 31104, fnv: 0x2084_7661_feed_8a31, from: 0x3544, to: 0x3548, every_host: true, words: &[0xBE82_0440] },
    Code { len: 31104, fnv: 0x2084_7661_feed_8a31, from: 0x354c, to: 0x3550, every_host: true, words: &[0xBE82_0440] },
    Code { len: 31104, fnv: 0xc044_7471_7a87_99e9, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_0440] },
    Code { len: 31104, fnv: 0xc044_7471_7a87_99e9, from: 0x1fc, to: 0x200, every_host: true, words: &[0xBE82_0440] },
    Code { len: 31104, fnv: 0xc044_7471_7a87_99e9, from: 0x204, to: 0x208, every_host: true, words: &[0xBE82_0440] },
    Code { len: 31104, fnv: 0xc044_7471_7a87_99e9, from: 0x308, to: 0x30c, every_host: true, words: &[0xBE82_0440] },
    Code { len: 31104, fnv: 0xc044_7471_7a87_99e9, from: 0x310, to: 0x314, every_host: true, words: &[0xBE82_0440] },
    Code { len: 31104, fnv: 0xc044_7471_7a87_99e9, from: 0x3544, to: 0x3548, every_host: true, words: &[0xBE82_0440] },
    Code { len: 31104, fnv: 0xc044_7471_7a87_99e9, from: 0x354c, to: 0x3550, every_host: true, words: &[0xBE82_0440] },
    Code { len: 30720, fnv: 0x28e7_d191_a7a8_ef0b, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_043C] },
    Code { len: 30720, fnv: 0x28e7_d191_a7a8_ef0b, from: 0x1fc, to: 0x200, every_host: true, words: &[0xBE82_043C] },
    Code { len: 30720, fnv: 0x28e7_d191_a7a8_ef0b, from: 0x204, to: 0x208, every_host: true, words: &[0xBE82_043C] },
    Code { len: 30720, fnv: 0x28e7_d191_a7a8_ef0b, from: 0x308, to: 0x30c, every_host: true, words: &[0xBE82_043C] },
    Code { len: 30720, fnv: 0x28e7_d191_a7a8_ef0b, from: 0x310, to: 0x314, every_host: true, words: &[0xBE82_043C] },
    Code { len: 30720, fnv: 0x28e7_d191_a7a8_ef0b, from: 0x387c, to: 0x3880, every_host: true, words: &[0xBE84_043C] },
    Code { len: 30720, fnv: 0x28e7_d191_a7a8_ef0b, from: 0x3884, to: 0x3888, every_host: true, words: &[0xBE84_043C] },
    Code { len: 30720, fnv: 0xfccc_8361_b41c_a9ca, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_043C] },
    Code { len: 30720, fnv: 0xfccc_8361_b41c_a9ca, from: 0x1fc, to: 0x200, every_host: true, words: &[0xBE82_043C] },
    Code { len: 30720, fnv: 0xfccc_8361_b41c_a9ca, from: 0x204, to: 0x208, every_host: true, words: &[0xBE82_043C] },
    Code { len: 30720, fnv: 0xfccc_8361_b41c_a9ca, from: 0x308, to: 0x30c, every_host: true, words: &[0xBE82_043C] },
    Code { len: 30720, fnv: 0xfccc_8361_b41c_a9ca, from: 0x310, to: 0x314, every_host: true, words: &[0xBE82_043C] },
    Code { len: 30720, fnv: 0xfccc_8361_b41c_a9ca, from: 0x387c, to: 0x3880, every_host: true, words: &[0xBE84_043C] },
    Code { len: 30720, fnv: 0xfccc_8361_b41c_a9ca, from: 0x3884, to: 0x3888, every_host: true, words: &[0xBE84_043C] },
    Code { len: 960, fnv: 0xf5a3_443c_937b_6026, from: 0x148, to: 0x14c, every_host: true, words: &[0xBE82_040C] },
    Code { len: 960, fnv: 0x7398_33d4_595a_5403, from: 0x148, to: 0x14c, every_host: true, words: &[0xBE82_040C] },
    Code { len: 960, fnv: 0x14a1_c505_77ac_68ad, from: 0x148, to: 0x14c, every_host: true, words: &[0xBE82_040C] },
    Code { len: 960, fnv: 0x96be_ed29_410a_0a07, from: 0x148, to: 0x14c, every_host: true, words: &[0xBE82_040C] },
    Code { len: 960, fnv: 0xe7ad_3e46_8fa5_a1d6, from: 0x148, to: 0x14c, every_host: true, words: &[0xBE82_040C] },
    Code { len: 960, fnv: 0x2566_bef3_e1da_82b6, from: 0x148, to: 0x14c, every_host: true, words: &[0xBE82_040C] },
    Code { len: 960, fnv: 0x0fc9_bb54_b0e2_92ef, from: 0x148, to: 0x14c, every_host: true, words: &[0xBE82_040C] },
    Code { len: 960, fnv: 0x3d4e_5448_2b6b_b8b2, from: 0x148, to: 0x14c, every_host: true, words: &[0xBE82_040C] },
    Code { len: 1152, fnv: 0x7b9d_151f_7904_8144, from: 0xb8, to: 0xbc, every_host: true, words: &[0xBE82_040E] },
    Code { len: 1152, fnv: 0x7b9d_151f_7904_8144, from: 0x290, to: 0x294, every_host: true, words: &[0xBE82_040E] },
    Code { len: 1152, fnv: 0x04e1_640b_a3b1_ae7f, from: 0xb8, to: 0xbc, every_host: true, words: &[0xBE82_040E] },
    Code { len: 1152, fnv: 0x04e1_640b_a3b1_ae7f, from: 0x290, to: 0x294, every_host: true, words: &[0xBE82_040E] },
    Code { len: 1152, fnv: 0xfd43_707f_02c4_1359, from: 0xb8, to: 0xbc, every_host: true, words: &[0xBE82_040E] },
    Code { len: 1152, fnv: 0xfd43_707f_02c4_1359, from: 0x290, to: 0x294, every_host: true, words: &[0xBE82_040E] },
    Code { len: 1152, fnv: 0x824e_d5a0_9569_9a9a, from: 0xb8, to: 0xbc, every_host: true, words: &[0xBE82_040E] },
    Code { len: 1152, fnv: 0x824e_d5a0_9569_9a9a, from: 0x290, to: 0x294, every_host: true, words: &[0xBE82_040E] },
    Code { len: 1152, fnv: 0x76ff_59ec_574d_4b52, from: 0xb8, to: 0xbc, every_host: true, words: &[0xBE82_040E] },
    Code { len: 1152, fnv: 0x76ff_59ec_574d_4b52, from: 0x290, to: 0x294, every_host: true, words: &[0xBE82_040E] },
    Code { len: 1152, fnv: 0xf476_5c4e_d083_642c, from: 0xb8, to: 0xbc, every_host: true, words: &[0xBE82_040E] },
    Code { len: 1152, fnv: 0xf476_5c4e_d083_642c, from: 0x290, to: 0x294, every_host: true, words: &[0xBE82_040E] },
    Code { len: 1152, fnv: 0x6e77_79fe_129e_c561, from: 0xb8, to: 0xbc, every_host: true, words: &[0xBE82_040E] },
    Code { len: 1152, fnv: 0x6e77_79fe_129e_c561, from: 0x290, to: 0x294, every_host: true, words: &[0xBE82_040E] },
    Code { len: 1152, fnv: 0x82be_d5f5_666e_d963, from: 0xb8, to: 0xbc, every_host: true, words: &[0xBE82_040E] },
    Code { len: 1152, fnv: 0x82be_d5f5_666e_d963, from: 0x290, to: 0x294, every_host: true, words: &[0xBE82_040E] },
    Code { len: 24832, fnv: 0x16ff_9c24_c21a_4eed, from: 0xcc, to: 0xd0, every_host: true, words: &[0xBE82_0444] },
    Code { len: 24832, fnv: 0x16ff_9c24_c21a_4eed, from: 0x38c, to: 0x390, every_host: true, words: &[0xBE82_0444] },
    Code { len: 24832, fnv: 0x8908_1671_f8d2_b353, from: 0xcc, to: 0xd0, every_host: true, words: &[0xBE82_0444] },
    Code { len: 24832, fnv: 0x8908_1671_f8d2_b353, from: 0x38c, to: 0x390, every_host: true, words: &[0xBE82_0444] },
    Code { len: 24832, fnv: 0x0752_1a1f_28a4_67cd, from: 0xcc, to: 0xd0, every_host: true, words: &[0xBE82_0444] },
    Code { len: 24832, fnv: 0x0752_1a1f_28a4_67cd, from: 0x38c, to: 0x390, every_host: true, words: &[0xBE82_0444] },
    Code { len: 24832, fnv: 0xb645_5a40_922e_5843, from: 0xcc, to: 0xd0, every_host: true, words: &[0xBE82_0440] },
    Code { len: 24832, fnv: 0xb645_5a40_922e_5843, from: 0x38c, to: 0x390, every_host: true, words: &[0xBE82_0440] },
    Code { len: 24832, fnv: 0xfae4_383c_9824_3c0f, from: 0xcc, to: 0xd0, every_host: true, words: &[0xBE82_0440] },
    Code { len: 24832, fnv: 0xfae4_383c_9824_3c0f, from: 0x38c, to: 0x390, every_host: true, words: &[0xBE82_0440] },
    Code { len: 24832, fnv: 0x41ec_9088_8702_7011, from: 0xcc, to: 0xd0, every_host: true, words: &[0xBE82_0440] },
    Code { len: 24832, fnv: 0x41ec_9088_8702_7011, from: 0x38c, to: 0x390, every_host: true, words: &[0xBE82_0440] },
    Code { len: 24832, fnv: 0x2c52_7e22_5293_b616, from: 0xcc, to: 0xd0, every_host: true, words: &[0xBE82_0440] },
    Code { len: 24832, fnv: 0x2c52_7e22_5293_b616, from: 0x38c, to: 0x390, every_host: true, words: &[0xBE82_0440] },
    Code { len: 24832, fnv: 0xcb24_c1b8_14f2_9ca9, from: 0xcc, to: 0xd0, every_host: true, words: &[0xBE82_0440] },
    Code { len: 24832, fnv: 0xcb24_c1b8_14f2_9ca9, from: 0x38c, to: 0x390, every_host: true, words: &[0xBE82_0440] },
    Code { len: 24832, fnv: 0xe3bb_39f5_a5d5_b4d4, from: 0xcc, to: 0xd0, every_host: true, words: &[0xBE82_0440] },
    Code { len: 24832, fnv: 0xe3bb_39f5_a5d5_b4d4, from: 0x38c, to: 0x390, every_host: true, words: &[0xBE82_0440] },
    Code { len: 20224, fnv: 0x6d89_a7a8_f30c_cd53, from: 0xb0, to: 0xb4, every_host: true, words: &[0xBE82_0460] },
    Code { len: 25536, fnv: 0x261b_0e00_7cdd_f662, from: 0xcc, to: 0xd0, every_host: true, words: &[0xBE82_0440] },
    Code { len: 25536, fnv: 0x261b_0e00_7cdd_f662, from: 0x394, to: 0x398, every_host: true, words: &[0xBE82_0440] },
    Code { len: 25536, fnv: 0x66bc_bef6_def1_5d11, from: 0xcc, to: 0xd0, every_host: true, words: &[0xBE82_0440] },
    Code { len: 25536, fnv: 0x66bc_bef6_def1_5d11, from: 0x394, to: 0x398, every_host: true, words: &[0xBE82_0440] },
    Code { len: 25536, fnv: 0xd78f_453a_46f6_2605, from: 0xcc, to: 0xd0, every_host: true, words: &[0xBE82_0440] },
    Code { len: 25536, fnv: 0xd78f_453a_46f6_2605, from: 0x394, to: 0x398, every_host: true, words: &[0xBE82_0440] },
    Code { len: 20224, fnv: 0xfd1e_a81b_6a61_c127, from: 0xb0, to: 0xb4, every_host: true, words: &[0xBE82_0460] },
    Code { len: 21632, fnv: 0x1a8d_65d4_145d_d006, from: 0xb8, to: 0xbc, every_host: true, words: &[0xBE82_0446] },
    Code { len: 20992, fnv: 0x2038_572e_4108_e87e, from: 0xb8, to: 0xbc, every_host: true, words: &[0xBE82_045E] },
    Code { len: 23424, fnv: 0x7c3b_16a0_bfce_0b50, from: 0xb0, to: 0xb4, every_host: true, words: &[0xBE82_0450] },
    Code { len: 21056, fnv: 0x9cd5_a7a0_537c_4182, from: 0xb8, to: 0xbc, every_host: true, words: &[0xBE82_0460] },
    Code { len: 29632, fnv: 0x0af8_0d05_f583_057f, from: 0xcc, to: 0xd0, every_host: true, words: &[0xBE82_0444] },
    Code { len: 29632, fnv: 0x0af8_0d05_f583_057f, from: 0x3bc, to: 0x3c0, every_host: true, words: &[0xBE82_0444] },
    Code { len: 29632, fnv: 0x338e_9b10_3177_cc42, from: 0xcc, to: 0xd0, every_host: true, words: &[0xBE82_0444] },
    Code { len: 29632, fnv: 0x338e_9b10_3177_cc42, from: 0x3bc, to: 0x3c0, every_host: true, words: &[0xBE82_0444] },
    Code { len: 29632, fnv: 0x094f_4566_5e78_df57, from: 0xcc, to: 0xd0, every_host: true, words: &[0xBE82_0440] },
    Code { len: 29632, fnv: 0x094f_4566_5e78_df57, from: 0x3bc, to: 0x3c0, every_host: true, words: &[0xBE82_0440] },
    Code { len: 29632, fnv: 0x401e_6b0d_17c0_bf31, from: 0xcc, to: 0xd0, every_host: true, words: &[0xBE82_0440] },
    Code { len: 29632, fnv: 0x401e_6b0d_17c0_bf31, from: 0x3bc, to: 0x3c0, every_host: true, words: &[0xBE82_0440] },
    Code { len: 29632, fnv: 0x8329_d9c0_2f2e_0030, from: 0xcc, to: 0xd0, every_host: true, words: &[0xBE82_0440] },
    Code { len: 29632, fnv: 0x8329_d9c0_2f2e_0030, from: 0x3bc, to: 0x3c0, every_host: true, words: &[0xBE82_0440] },
    Code { len: 29632, fnv: 0xcc7e_3d9b_2199_d29b, from: 0xcc, to: 0xd0, every_host: true, words: &[0xBE82_0440] },
    Code { len: 29632, fnv: 0xcc7e_3d9b_2199_d29b, from: 0x3bc, to: 0x3c0, every_host: true, words: &[0xBE82_0440] },
    Code { len: 30272, fnv: 0x78aa_f27c_d6bc_872f, from: 0xcc, to: 0xd0, every_host: true, words: &[0xBE82_0436] },
    Code { len: 30272, fnv: 0x78aa_f27c_d6bc_872f, from: 0x3c4, to: 0x3c8, every_host: true, words: &[0xBE82_0436] },
    Code { len: 30272, fnv: 0xac37_aee5_e41d_5d9b, from: 0xcc, to: 0xd0, every_host: true, words: &[0xBE82_0436] },
    Code { len: 30272, fnv: 0xac37_aee5_e41d_5d9b, from: 0x3c4, to: 0x3c8, every_host: true, words: &[0xBE82_0436] },
    Code { len: 25024, fnv: 0xf7d0_9d45_cb25_4f2d, from: 0xcc, to: 0xd0, every_host: true, words: &[0xBE82_0444] },
    Code { len: 25024, fnv: 0xf7d0_9d45_cb25_4f2d, from: 0x38c, to: 0x390, every_host: true, words: &[0xBE82_0444] },
    Code { len: 25024, fnv: 0xe526_ebda_1975_df76, from: 0xcc, to: 0xd0, every_host: true, words: &[0xBE82_0444] },
    Code { len: 25024, fnv: 0xe526_ebda_1975_df76, from: 0x38c, to: 0x390, every_host: true, words: &[0xBE82_0444] },
    Code { len: 24832, fnv: 0x5c1f_0401_a04a_8652, from: 0xcc, to: 0xd0, every_host: true, words: &[0xBE82_0440] },
    Code { len: 24832, fnv: 0x5c1f_0401_a04a_8652, from: 0x38c, to: 0x390, every_host: true, words: &[0xBE82_0440] },
    Code { len: 24832, fnv: 0xa5c0_b3af_55fd_f5e5, from: 0xcc, to: 0xd0, every_host: true, words: &[0xBE82_0440] },
    Code { len: 24832, fnv: 0xa5c0_b3af_55fd_f5e5, from: 0x38c, to: 0x390, every_host: true, words: &[0xBE82_0440] },
    Code { len: 25024, fnv: 0x1916_db64_32e0_43b3, from: 0xcc, to: 0xd0, every_host: true, words: &[0xBE82_0444] },
    Code { len: 25024, fnv: 0x1916_db64_32e0_43b3, from: 0x38c, to: 0x390, every_host: true, words: &[0xBE82_0444] },
    Code { len: 25024, fnv: 0x5b21_fc6a_0ea7_0056, from: 0xcc, to: 0xd0, every_host: true, words: &[0xBE82_0444] },
    Code { len: 25024, fnv: 0x5b21_fc6a_0ea7_0056, from: 0x38c, to: 0x390, every_host: true, words: &[0xBE82_0444] },
    Code { len: 20224, fnv: 0xaad9_25e0_d96a_ad20, from: 0xb0, to: 0xb4, every_host: true, words: &[0xBE82_0460] },
    Code { len: 25408, fnv: 0xcb99_41c9_6321_8387, from: 0xcc, to: 0xd0, every_host: true, words: &[0xBE82_0440] },
    Code { len: 25408, fnv: 0xcb99_41c9_6321_8387, from: 0x394, to: 0x398, every_host: true, words: &[0xBE82_0440] },
    Code { len: 25408, fnv: 0xad54_4e06_0535_68d0, from: 0xcc, to: 0xd0, every_host: true, words: &[0xBE82_0440] },
    Code { len: 25408, fnv: 0xad54_4e06_0535_68d0, from: 0x394, to: 0x398, every_host: true, words: &[0xBE82_0440] },
    Code { len: 42496, fnv: 0xf828_54f9_1a65_9da4, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_0440] },
    Code { len: 42496, fnv: 0xf828_54f9_1a65_9da4, from: 0x1f4, to: 0x1f8, every_host: true, words: &[0xBE82_0440] },
    Code { len: 42496, fnv: 0xf828_54f9_1a65_9da4, from: 0x1fc, to: 0x200, every_host: true, words: &[0xBE82_0440] },
    Code { len: 42496, fnv: 0xf828_54f9_1a65_9da4, from: 0x300, to: 0x304, every_host: true, words: &[0xBE82_0440] },
    Code { len: 42496, fnv: 0xf828_54f9_1a65_9da4, from: 0x308, to: 0x30c, every_host: true, words: &[0xBE82_0440] },
    Code { len: 42496, fnv: 0xf828_54f9_1a65_9da4, from: 0x375c, to: 0x3760, every_host: true, words: &[0xBE84_0440] },
    Code { len: 42496, fnv: 0xf828_54f9_1a65_9da4, from: 0x3764, to: 0x3768, every_host: true, words: &[0xBE84_0440] },
    Code { len: 42496, fnv: 0xbd00_81c9_b345_4718, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_0440] },
    Code { len: 42496, fnv: 0xbd00_81c9_b345_4718, from: 0x1f4, to: 0x1f8, every_host: true, words: &[0xBE82_0440] },
    Code { len: 42496, fnv: 0xbd00_81c9_b345_4718, from: 0x1fc, to: 0x200, every_host: true, words: &[0xBE82_0440] },
    Code { len: 42496, fnv: 0xbd00_81c9_b345_4718, from: 0x300, to: 0x304, every_host: true, words: &[0xBE82_0440] },
    Code { len: 42496, fnv: 0xbd00_81c9_b345_4718, from: 0x308, to: 0x30c, every_host: true, words: &[0xBE82_0440] },
    Code { len: 42496, fnv: 0xbd00_81c9_b345_4718, from: 0x375c, to: 0x3760, every_host: true, words: &[0xBE84_0440] },
    Code { len: 42496, fnv: 0xbd00_81c9_b345_4718, from: 0x3764, to: 0x3768, every_host: true, words: &[0xBE84_0440] },
    Code { len: 41472, fnv: 0xf54b_864e_2692_7767, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_0444] },
    Code { len: 41472, fnv: 0xf54b_864e_2692_7767, from: 0x1f0, to: 0x1f4, every_host: true, words: &[0xBE82_0444] },
    Code { len: 41472, fnv: 0xf54b_864e_2692_7767, from: 0x1f8, to: 0x1fc, every_host: true, words: &[0xBE82_0444] },
    Code { len: 41472, fnv: 0xf54b_864e_2692_7767, from: 0x2f8, to: 0x2fc, every_host: true, words: &[0xBE82_0444] },
    Code { len: 41472, fnv: 0xf54b_864e_2692_7767, from: 0x300, to: 0x304, every_host: true, words: &[0xBE82_0444] },
    Code { len: 41472, fnv: 0xf54b_864e_2692_7767, from: 0x31fc, to: 0x3200, every_host: true, words: &[0xBE84_0444] },
    Code { len: 41472, fnv: 0xf54b_864e_2692_7767, from: 0x3204, to: 0x3208, every_host: true, words: &[0xBE84_0444] },
    Code { len: 41472, fnv: 0x88f5_7c77_c9f6_08aa, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_0444] },
    Code { len: 41472, fnv: 0x88f5_7c77_c9f6_08aa, from: 0x1f0, to: 0x1f4, every_host: true, words: &[0xBE82_0444] },
    Code { len: 41472, fnv: 0x88f5_7c77_c9f6_08aa, from: 0x1f8, to: 0x1fc, every_host: true, words: &[0xBE82_0444] },
    Code { len: 41472, fnv: 0x88f5_7c77_c9f6_08aa, from: 0x2f8, to: 0x2fc, every_host: true, words: &[0xBE82_0444] },
    Code { len: 41472, fnv: 0x88f5_7c77_c9f6_08aa, from: 0x300, to: 0x304, every_host: true, words: &[0xBE82_0444] },
    Code { len: 41472, fnv: 0x88f5_7c77_c9f6_08aa, from: 0x31fc, to: 0x3200, every_host: true, words: &[0xBE84_0444] },
    Code { len: 41472, fnv: 0x88f5_7c77_c9f6_08aa, from: 0x3204, to: 0x3208, every_host: true, words: &[0xBE84_0444] },
    Code { len: 42368, fnv: 0x1999_c9da_48ad_3a40, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_0440] },
    Code { len: 42368, fnv: 0x1999_c9da_48ad_3a40, from: 0x1f4, to: 0x1f8, every_host: true, words: &[0xBE82_0440] },
    Code { len: 42368, fnv: 0x1999_c9da_48ad_3a40, from: 0x1fc, to: 0x200, every_host: true, words: &[0xBE82_0440] },
    Code { len: 42368, fnv: 0x1999_c9da_48ad_3a40, from: 0x300, to: 0x304, every_host: true, words: &[0xBE82_0440] },
    Code { len: 42368, fnv: 0x1999_c9da_48ad_3a40, from: 0x308, to: 0x30c, every_host: true, words: &[0xBE82_0440] },
    Code { len: 42368, fnv: 0x1999_c9da_48ad_3a40, from: 0x36bc, to: 0x36c0, every_host: true, words: &[0xBE84_0440] },
    Code { len: 42368, fnv: 0x1999_c9da_48ad_3a40, from: 0x36c4, to: 0x36c8, every_host: true, words: &[0xBE84_0440] },
    Code { len: 42368, fnv: 0xd2e3_e4fe_9df2_b8cc, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_0440] },
    Code { len: 42368, fnv: 0xd2e3_e4fe_9df2_b8cc, from: 0x1f4, to: 0x1f8, every_host: true, words: &[0xBE82_0440] },
    Code { len: 42368, fnv: 0xd2e3_e4fe_9df2_b8cc, from: 0x1fc, to: 0x200, every_host: true, words: &[0xBE82_0440] },
    Code { len: 42368, fnv: 0xd2e3_e4fe_9df2_b8cc, from: 0x300, to: 0x304, every_host: true, words: &[0xBE82_0440] },
    Code { len: 42368, fnv: 0xd2e3_e4fe_9df2_b8cc, from: 0x308, to: 0x30c, every_host: true, words: &[0xBE82_0440] },
    Code { len: 42368, fnv: 0xd2e3_e4fe_9df2_b8cc, from: 0x36bc, to: 0x36c0, every_host: true, words: &[0xBE84_0440] },
    Code { len: 42368, fnv: 0xd2e3_e4fe_9df2_b8cc, from: 0x36c4, to: 0x36c8, every_host: true, words: &[0xBE84_0440] },
    Code { len: 41856, fnv: 0x7a03_e851_3acf_cc3f, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_0444] },
    Code { len: 41856, fnv: 0x7a03_e851_3acf_cc3f, from: 0x1f0, to: 0x1f4, every_host: true, words: &[0xBE82_0444] },
    Code { len: 41856, fnv: 0x7a03_e851_3acf_cc3f, from: 0x1f8, to: 0x1fc, every_host: true, words: &[0xBE82_0444] },
    Code { len: 41856, fnv: 0x7a03_e851_3acf_cc3f, from: 0x2f8, to: 0x2fc, every_host: true, words: &[0xBE82_0444] },
    Code { len: 41856, fnv: 0x7a03_e851_3acf_cc3f, from: 0x300, to: 0x304, every_host: true, words: &[0xBE82_0444] },
    Code { len: 41856, fnv: 0x7a03_e851_3acf_cc3f, from: 0x3384, to: 0x3388, every_host: true, words: &[0xBE84_0444] },
    Code { len: 41856, fnv: 0x7a03_e851_3acf_cc3f, from: 0x338c, to: 0x3390, every_host: true, words: &[0xBE84_0444] },
    Code { len: 41856, fnv: 0xeeff_094a_2e1a_da18, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_0444] },
    Code { len: 41856, fnv: 0xeeff_094a_2e1a_da18, from: 0x1f0, to: 0x1f4, every_host: true, words: &[0xBE82_0444] },
    Code { len: 41856, fnv: 0xeeff_094a_2e1a_da18, from: 0x1f8, to: 0x1fc, every_host: true, words: &[0xBE82_0444] },
    Code { len: 41856, fnv: 0xeeff_094a_2e1a_da18, from: 0x2f8, to: 0x2fc, every_host: true, words: &[0xBE82_0444] },
    Code { len: 41856, fnv: 0xeeff_094a_2e1a_da18, from: 0x300, to: 0x304, every_host: true, words: &[0xBE82_0444] },
    Code { len: 41856, fnv: 0xeeff_094a_2e1a_da18, from: 0x3384, to: 0x3388, every_host: true, words: &[0xBE84_0444] },
    Code { len: 41856, fnv: 0xeeff_094a_2e1a_da18, from: 0x338c, to: 0x3390, every_host: true, words: &[0xBE84_0444] },
    Code { len: 41536, fnv: 0x2446_bb73_2313_5888, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_0444] },
    Code { len: 41536, fnv: 0x2446_bb73_2313_5888, from: 0x1f0, to: 0x1f4, every_host: true, words: &[0xBE82_0444] },
    Code { len: 41536, fnv: 0x2446_bb73_2313_5888, from: 0x1f8, to: 0x1fc, every_host: true, words: &[0xBE82_0444] },
    Code { len: 41536, fnv: 0x2446_bb73_2313_5888, from: 0x2f8, to: 0x2fc, every_host: true, words: &[0xBE82_0444] },
    Code { len: 41536, fnv: 0x2446_bb73_2313_5888, from: 0x300, to: 0x304, every_host: true, words: &[0xBE82_0444] },
    Code { len: 41536, fnv: 0x2446_bb73_2313_5888, from: 0x321c, to: 0x3220, every_host: true, words: &[0xBE84_0444] },
    Code { len: 41536, fnv: 0x2446_bb73_2313_5888, from: 0x3224, to: 0x3228, every_host: true, words: &[0xBE84_0444] },
    Code { len: 41536, fnv: 0xb191_8e0a_f19f_c602, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_0444] },
    Code { len: 41536, fnv: 0xb191_8e0a_f19f_c602, from: 0x1f0, to: 0x1f4, every_host: true, words: &[0xBE82_0444] },
    Code { len: 41536, fnv: 0xb191_8e0a_f19f_c602, from: 0x1f8, to: 0x1fc, every_host: true, words: &[0xBE82_0444] },
    Code { len: 41536, fnv: 0xb191_8e0a_f19f_c602, from: 0x2f8, to: 0x2fc, every_host: true, words: &[0xBE82_0444] },
    Code { len: 41536, fnv: 0xb191_8e0a_f19f_c602, from: 0x300, to: 0x304, every_host: true, words: &[0xBE82_0444] },
    Code { len: 41536, fnv: 0xb191_8e0a_f19f_c602, from: 0x321c, to: 0x3220, every_host: true, words: &[0xBE84_0444] },
    Code { len: 41536, fnv: 0xb191_8e0a_f19f_c602, from: 0x3224, to: 0x3228, every_host: true, words: &[0xBE84_0444] },
    Code { len: 41728, fnv: 0xda5e_201f_8533_afb0, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_0440] },
    Code { len: 41728, fnv: 0xda5e_201f_8533_afb0, from: 0x1f0, to: 0x1f4, every_host: true, words: &[0xBE82_0440] },
    Code { len: 41728, fnv: 0xda5e_201f_8533_afb0, from: 0x1f8, to: 0x1fc, every_host: true, words: &[0xBE82_0440] },
    Code { len: 41728, fnv: 0xda5e_201f_8533_afb0, from: 0x2f8, to: 0x2fc, every_host: true, words: &[0xBE82_0440] },
    Code { len: 41728, fnv: 0xda5e_201f_8533_afb0, from: 0x300, to: 0x304, every_host: true, words: &[0xBE82_0440] },
    Code { len: 41728, fnv: 0xda5e_201f_8533_afb0, from: 0x3834, to: 0x3838, every_host: true, words: &[0xBE84_0440] },
    Code { len: 41728, fnv: 0xda5e_201f_8533_afb0, from: 0x383c, to: 0x3840, every_host: true, words: &[0xBE84_0440] },
    Code { len: 41728, fnv: 0x5e94_bfcb_b402_55cc, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_0440] },
    Code { len: 41728, fnv: 0x5e94_bfcb_b402_55cc, from: 0x1f0, to: 0x1f4, every_host: true, words: &[0xBE82_0440] },
    Code { len: 41728, fnv: 0x5e94_bfcb_b402_55cc, from: 0x1f8, to: 0x1fc, every_host: true, words: &[0xBE82_0440] },
    Code { len: 41728, fnv: 0x5e94_bfcb_b402_55cc, from: 0x2f8, to: 0x2fc, every_host: true, words: &[0xBE82_0440] },
    Code { len: 41728, fnv: 0x5e94_bfcb_b402_55cc, from: 0x300, to: 0x304, every_host: true, words: &[0xBE82_0440] },
    Code { len: 41728, fnv: 0x5e94_bfcb_b402_55cc, from: 0x3834, to: 0x3838, every_host: true, words: &[0xBE84_0440] },
    Code { len: 41728, fnv: 0x5e94_bfcb_b402_55cc, from: 0x383c, to: 0x3840, every_host: true, words: &[0xBE84_0440] },
    Code { len: 43776, fnv: 0x0c80_af44_258f_d48c, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_043E] },
    Code { len: 43776, fnv: 0x4bb2_b643_9058_b9ff, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_043E] },
    Code { len: 44032, fnv: 0xe2c3_6705_d37e_c70d, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_0440] },
    Code { len: 44032, fnv: 0x87fb_1dcc_5c67_1c2b, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_0440] },
    Code { len: 40000, fnv: 0x50c4_3779_db27_9408, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_0440] },
    Code { len: 40000, fnv: 0xedf1_6df3_7088_1263, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_0440] },
    Code { len: 43200, fnv: 0x9071_1f9d_974f_dfa6, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_0442] },
    Code { len: 43200, fnv: 0x5ec6_1329_3ac5_43f9, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_0442] },
    Code { len: 39680, fnv: 0xab91_13bc_e61b_9001, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_0440] },
    Code { len: 39680, fnv: 0xa60c_f1b8_a9aa_ae55, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_0440] },
    Code { len: 42048, fnv: 0x100d_8bc8_665b_9c90, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_043C] },
    Code { len: 42048, fnv: 0x093c_8239_cc7a_991b, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_043C] },
    Code { len: 39616, fnv: 0x4778_0c95_1514_3ee1, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_043C] },
    Code { len: 39616, fnv: 0xc3a0_9bbc_563d_d8f5, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_043C] },
    Code { len: 41408, fnv: 0xb96a_b51e_ec9f_b965, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_043C] },
    Code { len: 41408, fnv: 0xf849_c213_4a76_fb06, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_043C] },
    Code { len: 43904, fnv: 0xd177_3dc2_4ce3_ac66, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_0442] },
    Code { len: 43904, fnv: 0x9679_75c9_d1f6_e498, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_0442] },
    Code { len: 43200, fnv: 0xaf4d_cb74_1336_17ba, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_0442] },
    Code { len: 43200, fnv: 0x6273_83aa_da79_8cd9, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_0442] },
    Code { len: 39616, fnv: 0x904b_3dba_bfdc_b509, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_043C] },
    Code { len: 39616, fnv: 0xfd8e_f085_bebc_9076, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_043C] },
    Code { len: 42048, fnv: 0x59d7_bcd0_68f3_3a54, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_043C] },
    Code { len: 42048, fnv: 0x0c28_edd9_0f27_8610, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_043C] },
    Code { len: 42048, fnv: 0xfd64_4c3d_4b5c_3b49, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_0440] },
    Code { len: 42048, fnv: 0x062a_770e_f282_0362, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_0440] },
    Code { len: 40000, fnv: 0xee25_7356_1dc4_b526, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_0440] },
    Code { len: 40000, fnv: 0x5e0e_f81c_2a02_0161, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_0440] },
    Code { len: 37888, fnv: 0xbc32_5c73_185d_f57a, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_0442] },
    Code { len: 37888, fnv: 0x892c_227a_8007_36dd, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_0442] },
    Code { len: 37696, fnv: 0x4b2b_0978_0a48_bd2b, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_0442] },
    Code { len: 37696, fnv: 0xd255_0f7d_3cea_ed3b, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_0442] },
    Code { len: 44544, fnv: 0xd2bc_9f61_9a7b_a27a, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_0440] },
    Code { len: 44544, fnv: 0xd2bc_9f61_9a7b_a27a, from: 0x1fc, to: 0x200, every_host: true, words: &[0xBE82_0440] },
    Code { len: 44544, fnv: 0xd2bc_9f61_9a7b_a27a, from: 0x204, to: 0x208, every_host: true, words: &[0xBE82_0440] },
    Code { len: 44544, fnv: 0xd2bc_9f61_9a7b_a27a, from: 0x308, to: 0x30c, every_host: true, words: &[0xBE82_0440] },
    Code { len: 44544, fnv: 0xd2bc_9f61_9a7b_a27a, from: 0x310, to: 0x314, every_host: true, words: &[0xBE82_0440] },
    Code { len: 44544, fnv: 0xd2bc_9f61_9a7b_a27a, from: 0x37cc, to: 0x37d0, every_host: true, words: &[0xBE84_0440] },
    Code { len: 44544, fnv: 0xd2bc_9f61_9a7b_a27a, from: 0x37d4, to: 0x37d8, every_host: true, words: &[0xBE84_0440] },
    Code { len: 44544, fnv: 0x3e4a_b454_2d4e_ad4c, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_0440] },
    Code { len: 44544, fnv: 0x3e4a_b454_2d4e_ad4c, from: 0x1fc, to: 0x200, every_host: true, words: &[0xBE82_0440] },
    Code { len: 44544, fnv: 0x3e4a_b454_2d4e_ad4c, from: 0x204, to: 0x208, every_host: true, words: &[0xBE82_0440] },
    Code { len: 44544, fnv: 0x3e4a_b454_2d4e_ad4c, from: 0x308, to: 0x30c, every_host: true, words: &[0xBE82_0440] },
    Code { len: 44544, fnv: 0x3e4a_b454_2d4e_ad4c, from: 0x310, to: 0x314, every_host: true, words: &[0xBE82_0440] },
    Code { len: 44544, fnv: 0x3e4a_b454_2d4e_ad4c, from: 0x37cc, to: 0x37d0, every_host: true, words: &[0xBE84_0440] },
    Code { len: 44544, fnv: 0x3e4a_b454_2d4e_ad4c, from: 0x37d4, to: 0x37d8, every_host: true, words: &[0xBE84_0440] },
    Code { len: 43648, fnv: 0x53f7_79ae_998b_7f72, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_0444] },
    Code { len: 43648, fnv: 0x53f7_79ae_998b_7f72, from: 0x1fc, to: 0x200, every_host: true, words: &[0xBE82_0444] },
    Code { len: 43648, fnv: 0x53f7_79ae_998b_7f72, from: 0x204, to: 0x208, every_host: true, words: &[0xBE82_0444] },
    Code { len: 43648, fnv: 0x53f7_79ae_998b_7f72, from: 0x308, to: 0x30c, every_host: true, words: &[0xBE82_0444] },
    Code { len: 43648, fnv: 0x53f7_79ae_998b_7f72, from: 0x310, to: 0x314, every_host: true, words: &[0xBE82_0444] },
    Code { len: 43648, fnv: 0x53f7_79ae_998b_7f72, from: 0x3374, to: 0x3378, every_host: true, words: &[0xBE84_0444] },
    Code { len: 43648, fnv: 0x53f7_79ae_998b_7f72, from: 0x337c, to: 0x3380, every_host: true, words: &[0xBE84_0444] },
    Code { len: 43648, fnv: 0xb6d1_90b6_e446_6bba, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_0444] },
    Code { len: 43648, fnv: 0xb6d1_90b6_e446_6bba, from: 0x1fc, to: 0x200, every_host: true, words: &[0xBE82_0444] },
    Code { len: 43648, fnv: 0xb6d1_90b6_e446_6bba, from: 0x204, to: 0x208, every_host: true, words: &[0xBE82_0444] },
    Code { len: 43648, fnv: 0xb6d1_90b6_e446_6bba, from: 0x308, to: 0x30c, every_host: true, words: &[0xBE82_0444] },
    Code { len: 43648, fnv: 0xb6d1_90b6_e446_6bba, from: 0x310, to: 0x314, every_host: true, words: &[0xBE82_0444] },
    Code { len: 43648, fnv: 0xb6d1_90b6_e446_6bba, from: 0x3374, to: 0x3378, every_host: true, words: &[0xBE84_0444] },
    Code { len: 43648, fnv: 0xb6d1_90b6_e446_6bba, from: 0x337c, to: 0x3380, every_host: true, words: &[0xBE84_0444] },
    Code { len: 44352, fnv: 0x37b0_7c9b_efcc_c21b, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_0440] },
    Code { len: 44352, fnv: 0x37b0_7c9b_efcc_c21b, from: 0x1fc, to: 0x200, every_host: true, words: &[0xBE82_0440] },
    Code { len: 44352, fnv: 0x37b0_7c9b_efcc_c21b, from: 0x204, to: 0x208, every_host: true, words: &[0xBE82_0440] },
    Code { len: 44352, fnv: 0x37b0_7c9b_efcc_c21b, from: 0x308, to: 0x30c, every_host: true, words: &[0xBE82_0440] },
    Code { len: 44352, fnv: 0x37b0_7c9b_efcc_c21b, from: 0x310, to: 0x314, every_host: true, words: &[0xBE82_0440] },
    Code { len: 44352, fnv: 0x37b0_7c9b_efcc_c21b, from: 0x370c, to: 0x3710, every_host: true, words: &[0xBE84_0440] },
    Code { len: 44352, fnv: 0x37b0_7c9b_efcc_c21b, from: 0x3714, to: 0x3718, every_host: true, words: &[0xBE84_0440] },
    Code { len: 44352, fnv: 0xd56c_b1d4_9847_da78, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_0440] },
    Code { len: 44352, fnv: 0xd56c_b1d4_9847_da78, from: 0x1fc, to: 0x200, every_host: true, words: &[0xBE82_0440] },
    Code { len: 44352, fnv: 0xd56c_b1d4_9847_da78, from: 0x204, to: 0x208, every_host: true, words: &[0xBE82_0440] },
    Code { len: 44352, fnv: 0xd56c_b1d4_9847_da78, from: 0x308, to: 0x30c, every_host: true, words: &[0xBE82_0440] },
    Code { len: 44352, fnv: 0xd56c_b1d4_9847_da78, from: 0x310, to: 0x314, every_host: true, words: &[0xBE82_0440] },
    Code { len: 44352, fnv: 0xd56c_b1d4_9847_da78, from: 0x370c, to: 0x3710, every_host: true, words: &[0xBE84_0440] },
    Code { len: 44352, fnv: 0xd56c_b1d4_9847_da78, from: 0x3714, to: 0x3718, every_host: true, words: &[0xBE84_0440] },
    Code { len: 44224, fnv: 0xd0f4_eeb3_cf2a_18b5, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_0440] },
    Code { len: 44224, fnv: 0xd0f4_eeb3_cf2a_18b5, from: 0x1fc, to: 0x200, every_host: true, words: &[0xBE82_0440] },
    Code { len: 44224, fnv: 0xd0f4_eeb3_cf2a_18b5, from: 0x204, to: 0x208, every_host: true, words: &[0xBE82_0440] },
    Code { len: 44224, fnv: 0xd0f4_eeb3_cf2a_18b5, from: 0x308, to: 0x30c, every_host: true, words: &[0xBE82_0440] },
    Code { len: 44224, fnv: 0xd0f4_eeb3_cf2a_18b5, from: 0x310, to: 0x314, every_host: true, words: &[0xBE82_0440] },
    Code { len: 44224, fnv: 0xd0f4_eeb3_cf2a_18b5, from: 0x35c4, to: 0x35c8, every_host: true, words: &[0xBE84_0440] },
    Code { len: 44224, fnv: 0xd0f4_eeb3_cf2a_18b5, from: 0x35cc, to: 0x35d0, every_host: true, words: &[0xBE84_0440] },
    Code { len: 44224, fnv: 0xbf62_e6ce_af28_0e86, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_0440] },
    Code { len: 44224, fnv: 0xbf62_e6ce_af28_0e86, from: 0x1fc, to: 0x200, every_host: true, words: &[0xBE82_0440] },
    Code { len: 44224, fnv: 0xbf62_e6ce_af28_0e86, from: 0x204, to: 0x208, every_host: true, words: &[0xBE82_0440] },
    Code { len: 44224, fnv: 0xbf62_e6ce_af28_0e86, from: 0x308, to: 0x30c, every_host: true, words: &[0xBE82_0440] },
    Code { len: 44224, fnv: 0xbf62_e6ce_af28_0e86, from: 0x310, to: 0x314, every_host: true, words: &[0xBE82_0440] },
    Code { len: 44224, fnv: 0xbf62_e6ce_af28_0e86, from: 0x35c4, to: 0x35c8, every_host: true, words: &[0xBE84_0440] },
    Code { len: 44224, fnv: 0xbf62_e6ce_af28_0e86, from: 0x35cc, to: 0x35d0, every_host: true, words: &[0xBE84_0440] },
    Code { len: 44352, fnv: 0x5248_7da4_156e_c1fc, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_0444] },
    Code { len: 44352, fnv: 0x5248_7da4_156e_c1fc, from: 0x1fc, to: 0x200, every_host: true, words: &[0xBE82_0444] },
    Code { len: 44352, fnv: 0x5248_7da4_156e_c1fc, from: 0x204, to: 0x208, every_host: true, words: &[0xBE82_0444] },
    Code { len: 44352, fnv: 0x5248_7da4_156e_c1fc, from: 0x308, to: 0x30c, every_host: true, words: &[0xBE82_0444] },
    Code { len: 44352, fnv: 0x5248_7da4_156e_c1fc, from: 0x310, to: 0x314, every_host: true, words: &[0xBE82_0444] },
    Code { len: 44352, fnv: 0x5248_7da4_156e_c1fc, from: 0x355c, to: 0x3560, every_host: true, words: &[0xBE84_0444] },
    Code { len: 44352, fnv: 0x5248_7da4_156e_c1fc, from: 0x3564, to: 0x3568, every_host: true, words: &[0xBE84_0444] },
    Code { len: 44352, fnv: 0x3c41_e9c4_c823_e568, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_0444] },
    Code { len: 44352, fnv: 0x3c41_e9c4_c823_e568, from: 0x1fc, to: 0x200, every_host: true, words: &[0xBE82_0444] },
    Code { len: 44352, fnv: 0x3c41_e9c4_c823_e568, from: 0x204, to: 0x208, every_host: true, words: &[0xBE82_0444] },
    Code { len: 44352, fnv: 0x3c41_e9c4_c823_e568, from: 0x308, to: 0x30c, every_host: true, words: &[0xBE82_0444] },
    Code { len: 44352, fnv: 0x3c41_e9c4_c823_e568, from: 0x310, to: 0x314, every_host: true, words: &[0xBE82_0444] },
    Code { len: 44352, fnv: 0x3c41_e9c4_c823_e568, from: 0x355c, to: 0x3560, every_host: true, words: &[0xBE84_0444] },
    Code { len: 44352, fnv: 0x3c41_e9c4_c823_e568, from: 0x3564, to: 0x3568, every_host: true, words: &[0xBE84_0444] },
    Code { len: 43840, fnv: 0x8a4c_16d0_c3cb_3469, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_0440] },
    Code { len: 43840, fnv: 0x8a4c_16d0_c3cb_3469, from: 0x1fc, to: 0x200, every_host: true, words: &[0xBE82_0440] },
    Code { len: 43840, fnv: 0x8a4c_16d0_c3cb_3469, from: 0x204, to: 0x208, every_host: true, words: &[0xBE82_0440] },
    Code { len: 43840, fnv: 0x8a4c_16d0_c3cb_3469, from: 0x308, to: 0x30c, every_host: true, words: &[0xBE82_0440] },
    Code { len: 43840, fnv: 0x8a4c_16d0_c3cb_3469, from: 0x310, to: 0x314, every_host: true, words: &[0xBE82_0440] },
    Code { len: 43840, fnv: 0x8a4c_16d0_c3cb_3469, from: 0x3894, to: 0x3898, every_host: true, words: &[0xBE84_0440] },
    Code { len: 43840, fnv: 0x8a4c_16d0_c3cb_3469, from: 0x389c, to: 0x38a0, every_host: true, words: &[0xBE84_0440] },
    Code { len: 43840, fnv: 0xf071_5411_98e6_a049, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_0440] },
    Code { len: 43840, fnv: 0xf071_5411_98e6_a049, from: 0x1fc, to: 0x200, every_host: true, words: &[0xBE82_0440] },
    Code { len: 43840, fnv: 0xf071_5411_98e6_a049, from: 0x204, to: 0x208, every_host: true, words: &[0xBE82_0440] },
    Code { len: 43840, fnv: 0xf071_5411_98e6_a049, from: 0x308, to: 0x30c, every_host: true, words: &[0xBE82_0440] },
    Code { len: 43840, fnv: 0xf071_5411_98e6_a049, from: 0x310, to: 0x314, every_host: true, words: &[0xBE82_0440] },
    Code { len: 43840, fnv: 0xf071_5411_98e6_a049, from: 0x3894, to: 0x3898, every_host: true, words: &[0xBE84_0440] },
    Code { len: 43840, fnv: 0xf071_5411_98e6_a049, from: 0x389c, to: 0x38a0, every_host: true, words: &[0xBE84_0440] },
    Code { len: 47360, fnv: 0xb732_1895_e6d1_5c56, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_0440] },
    Code { len: 47360, fnv: 0xb732_1895_e6d1_5c56, from: 0x2f4, to: 0x2f8, every_host: true, words: &[0xBE82_0440] },
    Code { len: 47360, fnv: 0xb732_1895_e6d1_5c56, from: 0x2fc, to: 0x300, every_host: true, words: &[0xBE82_0440] },
    Code { len: 47360, fnv: 0xb732_1895_e6d1_5c56, from: 0x36c4, to: 0x36c8, every_host: true, words: &[0xBE84_0440] },
    Code { len: 47360, fnv: 0xb732_1895_e6d1_5c56, from: 0x36cc, to: 0x36d0, every_host: true, words: &[0xBE84_0440] },
    Code { len: 47360, fnv: 0x96ea_a28f_4ae9_5b08, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_0440] },
    Code { len: 47360, fnv: 0x96ea_a28f_4ae9_5b08, from: 0x2f4, to: 0x2f8, every_host: true, words: &[0xBE82_0440] },
    Code { len: 47360, fnv: 0x96ea_a28f_4ae9_5b08, from: 0x2fc, to: 0x300, every_host: true, words: &[0xBE82_0440] },
    Code { len: 47360, fnv: 0x96ea_a28f_4ae9_5b08, from: 0x36c4, to: 0x36c8, every_host: true, words: &[0xBE84_0440] },
    Code { len: 47360, fnv: 0x96ea_a28f_4ae9_5b08, from: 0x36cc, to: 0x36d0, every_host: true, words: &[0xBE84_0440] },
    Code { len: 47424, fnv: 0x6d5a_8503_f7b5_7a0f, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_0440] },
    Code { len: 47424, fnv: 0x6d5a_8503_f7b5_7a0f, from: 0x2f4, to: 0x2f8, every_host: true, words: &[0xBE82_0440] },
    Code { len: 47424, fnv: 0x6d5a_8503_f7b5_7a0f, from: 0x2fc, to: 0x300, every_host: true, words: &[0xBE82_0440] },
    Code { len: 47424, fnv: 0x6d5a_8503_f7b5_7a0f, from: 0x36ac, to: 0x36b0, every_host: true, words: &[0xBE84_0440] },
    Code { len: 47424, fnv: 0x6d5a_8503_f7b5_7a0f, from: 0x36b4, to: 0x36b8, every_host: true, words: &[0xBE84_0440] },
    Code { len: 47424, fnv: 0x2446_0d7e_118c_460e, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_0440] },
    Code { len: 47424, fnv: 0x2446_0d7e_118c_460e, from: 0x2f4, to: 0x2f8, every_host: true, words: &[0xBE82_0440] },
    Code { len: 47424, fnv: 0x2446_0d7e_118c_460e, from: 0x2fc, to: 0x300, every_host: true, words: &[0xBE82_0440] },
    Code { len: 47424, fnv: 0x2446_0d7e_118c_460e, from: 0x36ac, to: 0x36b0, every_host: true, words: &[0xBE84_0440] },
    Code { len: 47424, fnv: 0x2446_0d7e_118c_460e, from: 0x36b4, to: 0x36b8, every_host: true, words: &[0xBE84_0440] },
    Code { len: 47360, fnv: 0xc637_ed0f_e24a_d399, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_0440] },
    Code { len: 47360, fnv: 0xc637_ed0f_e24a_d399, from: 0x2f4, to: 0x2f8, every_host: true, words: &[0xBE82_0440] },
    Code { len: 47360, fnv: 0xc637_ed0f_e24a_d399, from: 0x2fc, to: 0x300, every_host: true, words: &[0xBE82_0440] },
    Code { len: 47360, fnv: 0xc637_ed0f_e24a_d399, from: 0x36c4, to: 0x36c8, every_host: true, words: &[0xBE84_0440] },
    Code { len: 47360, fnv: 0xc637_ed0f_e24a_d399, from: 0x36cc, to: 0x36d0, every_host: true, words: &[0xBE84_0440] },
    Code { len: 47360, fnv: 0x5a80_6ed5_dcd1_7563, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_0440] },
    Code { len: 47360, fnv: 0x5a80_6ed5_dcd1_7563, from: 0x2f4, to: 0x2f8, every_host: true, words: &[0xBE82_0440] },
    Code { len: 47360, fnv: 0x5a80_6ed5_dcd1_7563, from: 0x2fc, to: 0x300, every_host: true, words: &[0xBE82_0440] },
    Code { len: 47360, fnv: 0x5a80_6ed5_dcd1_7563, from: 0x36c4, to: 0x36c8, every_host: true, words: &[0xBE84_0440] },
    Code { len: 47360, fnv: 0x5a80_6ed5_dcd1_7563, from: 0x36cc, to: 0x36d0, every_host: true, words: &[0xBE84_0440] },
    Code { len: 47232, fnv: 0xb2bc_8c5f_3649_8c66, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_0440] },
    Code { len: 47232, fnv: 0xb2bc_8c5f_3649_8c66, from: 0x2f4, to: 0x2f8, every_host: true, words: &[0xBE82_0440] },
    Code { len: 47232, fnv: 0xb2bc_8c5f_3649_8c66, from: 0x2fc, to: 0x300, every_host: true, words: &[0xBE82_0440] },
    Code { len: 47232, fnv: 0xb2bc_8c5f_3649_8c66, from: 0x35ec, to: 0x35f0, every_host: true, words: &[0xBE84_0440] },
    Code { len: 47232, fnv: 0xb2bc_8c5f_3649_8c66, from: 0x35f4, to: 0x35f8, every_host: true, words: &[0xBE84_0440] },
    Code { len: 47232, fnv: 0xab28_9a17_c679_d6db, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_0440] },
    Code { len: 47232, fnv: 0xab28_9a17_c679_d6db, from: 0x2f4, to: 0x2f8, every_host: true, words: &[0xBE82_0440] },
    Code { len: 47232, fnv: 0xab28_9a17_c679_d6db, from: 0x2fc, to: 0x300, every_host: true, words: &[0xBE82_0440] },
    Code { len: 47232, fnv: 0xab28_9a17_c679_d6db, from: 0x35ec, to: 0x35f0, every_host: true, words: &[0xBE84_0440] },
    Code { len: 47232, fnv: 0xab28_9a17_c679_d6db, from: 0x35f4, to: 0x35f8, every_host: true, words: &[0xBE84_0440] },
    Code { len: 47232, fnv: 0x25ab_4b3f_0bfd_b787, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_0440] },
    Code { len: 47232, fnv: 0x25ab_4b3f_0bfd_b787, from: 0x2f4, to: 0x2f8, every_host: true, words: &[0xBE82_0440] },
    Code { len: 47232, fnv: 0x25ab_4b3f_0bfd_b787, from: 0x2fc, to: 0x300, every_host: true, words: &[0xBE82_0440] },
    Code { len: 47232, fnv: 0x25ab_4b3f_0bfd_b787, from: 0x35ec, to: 0x35f0, every_host: true, words: &[0xBE84_0440] },
    Code { len: 47232, fnv: 0x25ab_4b3f_0bfd_b787, from: 0x35f4, to: 0x35f8, every_host: true, words: &[0xBE84_0440] },
    Code { len: 47232, fnv: 0x0b18_9472_f3a4_830d, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_0440] },
    Code { len: 47232, fnv: 0x0b18_9472_f3a4_830d, from: 0x2f4, to: 0x2f8, every_host: true, words: &[0xBE82_0440] },
    Code { len: 47232, fnv: 0x0b18_9472_f3a4_830d, from: 0x2fc, to: 0x300, every_host: true, words: &[0xBE82_0440] },
    Code { len: 47232, fnv: 0x0b18_9472_f3a4_830d, from: 0x35ec, to: 0x35f0, every_host: true, words: &[0xBE84_0440] },
    Code { len: 47232, fnv: 0x0b18_9472_f3a4_830d, from: 0x35f4, to: 0x35f8, every_host: true, words: &[0xBE84_0440] },
    Code { len: 46720, fnv: 0xfc7c_f6f3_fb5a_1821, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_0440] },
    Code { len: 46720, fnv: 0xfc7c_f6f3_fb5a_1821, from: 0x2f4, to: 0x2f8, every_host: true, words: &[0xBE82_0440] },
    Code { len: 46720, fnv: 0xfc7c_f6f3_fb5a_1821, from: 0x2fc, to: 0x300, every_host: true, words: &[0xBE82_0440] },
    Code { len: 46720, fnv: 0xfc7c_f6f3_fb5a_1821, from: 0x3914, to: 0x3918, every_host: true, words: &[0xBE84_0440] },
    Code { len: 46720, fnv: 0xfc7c_f6f3_fb5a_1821, from: 0x391c, to: 0x3920, every_host: true, words: &[0xBE84_0440] },
    Code { len: 46720, fnv: 0x4416_fae8_af6e_ca9f, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_0440] },
    Code { len: 46720, fnv: 0x4416_fae8_af6e_ca9f, from: 0x2f4, to: 0x2f8, every_host: true, words: &[0xBE82_0440] },
    Code { len: 46720, fnv: 0x4416_fae8_af6e_ca9f, from: 0x2fc, to: 0x300, every_host: true, words: &[0xBE82_0440] },
    Code { len: 46720, fnv: 0x4416_fae8_af6e_ca9f, from: 0x3914, to: 0x3918, every_host: true, words: &[0xBE84_0440] },
    Code { len: 46720, fnv: 0x4416_fae8_af6e_ca9f, from: 0x391c, to: 0x3920, every_host: true, words: &[0xBE84_0440] },
    Code { len: 44672, fnv: 0xc2ee_f075_24ee_bd6a, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_043C] },
    Code { len: 44672, fnv: 0x7aa2_c15e_0751_16c0, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_043C] },
    Code { len: 43648, fnv: 0xce74_6f99_1513_39a6, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_043C] },
    Code { len: 43648, fnv: 0xb86f_f4d8_9371_1d17, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_043C] },
    Code { len: 39616, fnv: 0x963e_6ba1_f5fc_e75a, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_0440] },
    Code { len: 39616, fnv: 0x54a6_aa7a_986f_fac0, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_0440] },
    Code { len: 44352, fnv: 0xdaac_9098_fd24_3c3b, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_0440] },
    Code { len: 44352, fnv: 0x278f_7a21_be26_9e37, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_0440] },
    Code { len: 39744, fnv: 0x205c_6452_32fb_5093, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_0440] },
    Code { len: 39744, fnv: 0x4f41_7685_537b_ecaf, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_0440] },
    Code { len: 42432, fnv: 0x0263_84a1_58b4_b492, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_043C] },
    Code { len: 42432, fnv: 0x4635_2082_9f0a_3ffb, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_043C] },
    Code { len: 39616, fnv: 0xc7e7_5ba4_67e6_fe85, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_043C] },
    Code { len: 39616, fnv: 0x62e2_8b5f_4781_3620, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_043C] },
    Code { len: 42432, fnv: 0x2c85_f96b_5e09_97f5, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_043C] },
    Code { len: 42432, fnv: 0xe81c_598a_429f_0f06, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_043C] },
    Code { len: 44672, fnv: 0xd092_8870_5ffa_02ac, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_0440] },
    Code { len: 44672, fnv: 0xc4f2_9d4c_e94a_9ad2, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_0440] },
    Code { len: 44160, fnv: 0x802a_128a_ec5a_e698, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_0440] },
    Code { len: 44160, fnv: 0x919c_ff14_b1e7_c1d0, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_0440] },
    Code { len: 39680, fnv: 0x9f7b_01ab_bdf3_a89f, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_0440] },
    Code { len: 39680, fnv: 0xe508_4d39_d391_ab1e, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_0440] },
    Code { len: 42432, fnv: 0xf200_04eb_ae4b_f7f2, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_043C] },
    Code { len: 42432, fnv: 0x43b2_e108_ad8f_2633, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_043C] },
    Code { len: 42432, fnv: 0x31df_b75c_17ff_851b, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_043C] },
    Code { len: 42432, fnv: 0xeee7_474a_cb89_a47b, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_043C] },
    Code { len: 39616, fnv: 0xeded_93eb_cf8e_de36, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_0440] },
    Code { len: 39616, fnv: 0x7767_dfea_97c8_1630, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_0440] },
    Code { len: 37632, fnv: 0xe420_3a3a_eeb0_24b6, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_043C] },
    Code { len: 37632, fnv: 0x8c8e_5315_e72b_0bbd, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_043C] },
    Code { len: 37824, fnv: 0x37a5_2147_ba88_b4dd, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_043C] },
    Code { len: 37824, fnv: 0x23fc_8f96_2074_3de1, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_043C] },
    Code { len: 10880, fnv: 0xdf7c_7329_2050_d0cf, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_044C] },
    Code { len: 10880, fnv: 0xdf7c_7329_2050_d0cf, from: 0x290, to: 0x294, every_host: true, words: &[0xBE8E_044C] },
    Code { len: 10880, fnv: 0xdf7c_7329_2050_d0cf, from: 0x298, to: 0x29c, every_host: true, words: &[0xBE8E_044C] },
    Code { len: 10880, fnv: 0xdf7c_7329_2050_d0cf, from: 0x12a0, to: 0x12a4, every_host: true, words: &[0xBE82_044C] },
    Code { len: 10880, fnv: 0xdf7c_7329_2050_d0cf, from: 0x12a8, to: 0x12ac, every_host: true, words: &[0xBE82_044C] },
    Code { len: 10880, fnv: 0xcc6e_5949_bb4a_2dc3, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_044C] },
    Code { len: 10880, fnv: 0xcc6e_5949_bb4a_2dc3, from: 0x290, to: 0x294, every_host: true, words: &[0xBE8E_044C] },
    Code { len: 10880, fnv: 0xcc6e_5949_bb4a_2dc3, from: 0x298, to: 0x29c, every_host: true, words: &[0xBE8E_044C] },
    Code { len: 10880, fnv: 0xcc6e_5949_bb4a_2dc3, from: 0x12a0, to: 0x12a4, every_host: true, words: &[0xBE82_044C] },
    Code { len: 10880, fnv: 0xcc6e_5949_bb4a_2dc3, from: 0x12a8, to: 0x12ac, every_host: true, words: &[0xBE82_044C] },
    Code { len: 10880, fnv: 0xc09d_8f72_51d5_c0e1, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_044C] },
    Code { len: 10880, fnv: 0xc09d_8f72_51d5_c0e1, from: 0x290, to: 0x294, every_host: true, words: &[0xBE8E_044C] },
    Code { len: 10880, fnv: 0xc09d_8f72_51d5_c0e1, from: 0x298, to: 0x29c, every_host: true, words: &[0xBE8E_044C] },
    Code { len: 10880, fnv: 0xc09d_8f72_51d5_c0e1, from: 0x12a0, to: 0x12a4, every_host: true, words: &[0xBE82_044C] },
    Code { len: 10880, fnv: 0xc09d_8f72_51d5_c0e1, from: 0x12a8, to: 0x12ac, every_host: true, words: &[0xBE82_044C] },
    Code { len: 10880, fnv: 0x48b6_4575_fbe4_55e2, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_044C] },
    Code { len: 10880, fnv: 0x48b6_4575_fbe4_55e2, from: 0x290, to: 0x294, every_host: true, words: &[0xBE8E_044C] },
    Code { len: 10880, fnv: 0x48b6_4575_fbe4_55e2, from: 0x298, to: 0x29c, every_host: true, words: &[0xBE8E_044C] },
    Code { len: 10880, fnv: 0x48b6_4575_fbe4_55e2, from: 0x12a0, to: 0x12a4, every_host: true, words: &[0xBE82_044C] },
    Code { len: 10880, fnv: 0x48b6_4575_fbe4_55e2, from: 0x12a8, to: 0x12ac, every_host: true, words: &[0xBE82_044C] },
    Code { len: 10752, fnv: 0x7013_30fc_b6c3_5e35, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_0454] },
    Code { len: 10752, fnv: 0x7013_30fc_b6c3_5e35, from: 0x27c, to: 0x280, every_host: true, words: &[0xBE82_0454] },
    Code { len: 10752, fnv: 0x7013_30fc_b6c3_5e35, from: 0x284, to: 0x288, every_host: true, words: &[0xBE82_0454] },
    Code { len: 10752, fnv: 0x7013_30fc_b6c3_5e35, from: 0x12b0, to: 0x12b4, every_host: true, words: &[0xBE82_0454] },
    Code { len: 10752, fnv: 0x7013_30fc_b6c3_5e35, from: 0x12b8, to: 0x12bc, every_host: true, words: &[0xBE82_0454] },
    Code { len: 10752, fnv: 0x3f53_9040_35f2_4e1a, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_0454] },
    Code { len: 10752, fnv: 0x3f53_9040_35f2_4e1a, from: 0x27c, to: 0x280, every_host: true, words: &[0xBE82_0454] },
    Code { len: 10752, fnv: 0x3f53_9040_35f2_4e1a, from: 0x284, to: 0x288, every_host: true, words: &[0xBE82_0454] },
    Code { len: 10752, fnv: 0x3f53_9040_35f2_4e1a, from: 0x12b0, to: 0x12b4, every_host: true, words: &[0xBE82_0454] },
    Code { len: 10752, fnv: 0x3f53_9040_35f2_4e1a, from: 0x12b8, to: 0x12bc, every_host: true, words: &[0xBE82_0454] },
    Code { len: 17472, fnv: 0xd019_eccb_58f2_621e, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_0458] },
    Code { len: 17472, fnv: 0xd019_eccb_58f2_621e, from: 0x3dc, to: 0x3e0, every_host: true, words: &[0xBE82_0458] },
    Code { len: 17472, fnv: 0xd019_eccb_58f2_621e, from: 0x3e4, to: 0x3e8, every_host: true, words: &[0xBE82_0458] },
    Code { len: 17472, fnv: 0xd019_eccb_58f2_621e, from: 0x2884, to: 0x2888, every_host: true, words: &[0xBE9C_0458] },
    Code { len: 17216, fnv: 0x4ac9_182f_09df_1708, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_0458] },
    Code { len: 17216, fnv: 0x4ac9_182f_09df_1708, from: 0x3dc, to: 0x3e0, every_host: true, words: &[0xBE82_0458] },
    Code { len: 17216, fnv: 0x4ac9_182f_09df_1708, from: 0x3e4, to: 0x3e8, every_host: true, words: &[0xBE82_0458] },
    Code { len: 17216, fnv: 0x4ac9_182f_09df_1708, from: 0x274c, to: 0x2750, every_host: true, words: &[0xBE9C_0458] },
    Code { len: 10880, fnv: 0x3646_64a6_b968_31e3, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_044C] },
    Code { len: 10880, fnv: 0x3646_64a6_b968_31e3, from: 0x290, to: 0x294, every_host: true, words: &[0xBE8E_044C] },
    Code { len: 10880, fnv: 0x3646_64a6_b968_31e3, from: 0x298, to: 0x29c, every_host: true, words: &[0xBE8E_044C] },
    Code { len: 10880, fnv: 0x3646_64a6_b968_31e3, from: 0x12a0, to: 0x12a4, every_host: true, words: &[0xBE82_044C] },
    Code { len: 10880, fnv: 0x3646_64a6_b968_31e3, from: 0x12a8, to: 0x12ac, every_host: true, words: &[0xBE82_044C] },
    Code { len: 10880, fnv: 0xdc99_c54a_9a5d_7e63, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_044C] },
    Code { len: 10880, fnv: 0xdc99_c54a_9a5d_7e63, from: 0x290, to: 0x294, every_host: true, words: &[0xBE8E_044C] },
    Code { len: 10880, fnv: 0xdc99_c54a_9a5d_7e63, from: 0x298, to: 0x29c, every_host: true, words: &[0xBE8E_044C] },
    Code { len: 10880, fnv: 0xdc99_c54a_9a5d_7e63, from: 0x12a0, to: 0x12a4, every_host: true, words: &[0xBE82_044C] },
    Code { len: 10880, fnv: 0xdc99_c54a_9a5d_7e63, from: 0x12a8, to: 0x12ac, every_host: true, words: &[0xBE82_044C] },
    Code { len: 10880, fnv: 0x0ccc_9939_e682_eb94, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_044C] },
    Code { len: 10880, fnv: 0x0ccc_9939_e682_eb94, from: 0x290, to: 0x294, every_host: true, words: &[0xBE8E_044C] },
    Code { len: 10880, fnv: 0x0ccc_9939_e682_eb94, from: 0x298, to: 0x29c, every_host: true, words: &[0xBE8E_044C] },
    Code { len: 10880, fnv: 0x0ccc_9939_e682_eb94, from: 0x12a0, to: 0x12a4, every_host: true, words: &[0xBE82_044C] },
    Code { len: 10880, fnv: 0x0ccc_9939_e682_eb94, from: 0x12a8, to: 0x12ac, every_host: true, words: &[0xBE82_044C] },
    Code { len: 10880, fnv: 0x7e90_f0cc_dbcc_939b, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_044C] },
    Code { len: 10880, fnv: 0x7e90_f0cc_dbcc_939b, from: 0x290, to: 0x294, every_host: true, words: &[0xBE8E_044C] },
    Code { len: 10880, fnv: 0x7e90_f0cc_dbcc_939b, from: 0x298, to: 0x29c, every_host: true, words: &[0xBE8E_044C] },
    Code { len: 10880, fnv: 0x7e90_f0cc_dbcc_939b, from: 0x12a0, to: 0x12a4, every_host: true, words: &[0xBE82_044C] },
    Code { len: 10880, fnv: 0x7e90_f0cc_dbcc_939b, from: 0x12a8, to: 0x12ac, every_host: true, words: &[0xBE82_044C] },
    Code { len: 10816, fnv: 0xd3df_53e1_e682_9278, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_0454] },
    Code { len: 10816, fnv: 0xd3df_53e1_e682_9278, from: 0x27c, to: 0x280, every_host: true, words: &[0xBE82_0454] },
    Code { len: 10816, fnv: 0xd3df_53e1_e682_9278, from: 0x284, to: 0x288, every_host: true, words: &[0xBE82_0454] },
    Code { len: 10816, fnv: 0xd3df_53e1_e682_9278, from: 0x12b0, to: 0x12b4, every_host: true, words: &[0xBE82_0454] },
    Code { len: 10816, fnv: 0xd3df_53e1_e682_9278, from: 0x12b8, to: 0x12bc, every_host: true, words: &[0xBE82_0454] },
    Code { len: 10816, fnv: 0x9555_9c00_28c4_d1d0, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_0454] },
    Code { len: 10816, fnv: 0x9555_9c00_28c4_d1d0, from: 0x27c, to: 0x280, every_host: true, words: &[0xBE82_0454] },
    Code { len: 10816, fnv: 0x9555_9c00_28c4_d1d0, from: 0x284, to: 0x288, every_host: true, words: &[0xBE82_0454] },
    Code { len: 10816, fnv: 0x9555_9c00_28c4_d1d0, from: 0x12b0, to: 0x12b4, every_host: true, words: &[0xBE82_0454] },
    Code { len: 10816, fnv: 0x9555_9c00_28c4_d1d0, from: 0x12b8, to: 0x12bc, every_host: true, words: &[0xBE82_0454] },
    Code { len: 13504, fnv: 0x2587_e665_06c8_4b82, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_0448] },
    Code { len: 13504, fnv: 0x2587_e665_06c8_4b82, from: 0x2c4, to: 0x2c8, every_host: true, words: &[0xBE82_0448] },
    Code { len: 13504, fnv: 0x2587_e665_06c8_4b82, from: 0x2cc, to: 0x2d0, every_host: true, words: &[0xBE82_0448] },
    Code { len: 13504, fnv: 0x2587_e665_06c8_4b82, from: 0x12f0, to: 0x12f4, every_host: true, words: &[0xBE82_0448] },
    Code { len: 13504, fnv: 0x2587_e665_06c8_4b82, from: 0x12f8, to: 0x12fc, every_host: true, words: &[0xBE82_0448] },
    Code { len: 13504, fnv: 0x23da_5226_0a25_fd0c, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_0448] },
    Code { len: 13504, fnv: 0x23da_5226_0a25_fd0c, from: 0x2c4, to: 0x2c8, every_host: true, words: &[0xBE82_0448] },
    Code { len: 13504, fnv: 0x23da_5226_0a25_fd0c, from: 0x2cc, to: 0x2d0, every_host: true, words: &[0xBE82_0448] },
    Code { len: 13504, fnv: 0x23da_5226_0a25_fd0c, from: 0x12f0, to: 0x12f4, every_host: true, words: &[0xBE82_0448] },
    Code { len: 13504, fnv: 0x23da_5226_0a25_fd0c, from: 0x12f8, to: 0x12fc, every_host: true, words: &[0xBE82_0448] },
    Code { len: 13568, fnv: 0x3674_e532_9cb2_5fce, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_043C] },
    Code { len: 13568, fnv: 0x3674_e532_9cb2_5fce, from: 0x2c4, to: 0x2c8, every_host: true, words: &[0xBE82_043C] },
    Code { len: 13568, fnv: 0x3674_e532_9cb2_5fce, from: 0x2cc, to: 0x2d0, every_host: true, words: &[0xBE82_043C] },
    Code { len: 13568, fnv: 0x3674_e532_9cb2_5fce, from: 0x12f0, to: 0x12f4, every_host: true, words: &[0xBE82_043C] },
    Code { len: 13568, fnv: 0x3674_e532_9cb2_5fce, from: 0x12f8, to: 0x12fc, every_host: true, words: &[0xBE82_043C] },
    Code { len: 13568, fnv: 0x85da_e0c6_5bf4_2480, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_043C] },
    Code { len: 13568, fnv: 0x85da_e0c6_5bf4_2480, from: 0x2c4, to: 0x2c8, every_host: true, words: &[0xBE82_043C] },
    Code { len: 13568, fnv: 0x85da_e0c6_5bf4_2480, from: 0x2cc, to: 0x2d0, every_host: true, words: &[0xBE82_043C] },
    Code { len: 13568, fnv: 0x85da_e0c6_5bf4_2480, from: 0x12f0, to: 0x12f4, every_host: true, words: &[0xBE82_043C] },
    Code { len: 13568, fnv: 0x85da_e0c6_5bf4_2480, from: 0x12f8, to: 0x12fc, every_host: true, words: &[0xBE82_043C] },
    Code { len: 13504, fnv: 0x9779_c761_c316_ea8a, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_043C] },
    Code { len: 13504, fnv: 0x9779_c761_c316_ea8a, from: 0x2c4, to: 0x2c8, every_host: true, words: &[0xBE82_043C] },
    Code { len: 13504, fnv: 0x9779_c761_c316_ea8a, from: 0x2cc, to: 0x2d0, every_host: true, words: &[0xBE82_043C] },
    Code { len: 13504, fnv: 0x9779_c761_c316_ea8a, from: 0x12f0, to: 0x12f4, every_host: true, words: &[0xBE82_043C] },
    Code { len: 13504, fnv: 0x9779_c761_c316_ea8a, from: 0x12f8, to: 0x12fc, every_host: true, words: &[0xBE82_043C] },
    Code { len: 13504, fnv: 0xc4fc_9177_af54_a4f7, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_043C] },
    Code { len: 13504, fnv: 0xc4fc_9177_af54_a4f7, from: 0x2c4, to: 0x2c8, every_host: true, words: &[0xBE82_043C] },
    Code { len: 13504, fnv: 0xc4fc_9177_af54_a4f7, from: 0x2cc, to: 0x2d0, every_host: true, words: &[0xBE82_043C] },
    Code { len: 13504, fnv: 0xc4fc_9177_af54_a4f7, from: 0x12f0, to: 0x12f4, every_host: true, words: &[0xBE82_043C] },
    Code { len: 13504, fnv: 0xc4fc_9177_af54_a4f7, from: 0x12f8, to: 0x12fc, every_host: true, words: &[0xBE82_043C] },
    Code { len: 13568, fnv: 0xbc50_8b28_6291_6755, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_043C] },
    Code { len: 13568, fnv: 0xbc50_8b28_6291_6755, from: 0x2c4, to: 0x2c8, every_host: true, words: &[0xBE82_043C] },
    Code { len: 13568, fnv: 0xbc50_8b28_6291_6755, from: 0x2cc, to: 0x2d0, every_host: true, words: &[0xBE82_043C] },
    Code { len: 13568, fnv: 0xbc50_8b28_6291_6755, from: 0x12f0, to: 0x12f4, every_host: true, words: &[0xBE82_043C] },
    Code { len: 13568, fnv: 0xbc50_8b28_6291_6755, from: 0x12f8, to: 0x12fc, every_host: true, words: &[0xBE82_043C] },
    Code { len: 13568, fnv: 0xc0e7_c268_6457_4e65, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_043C] },
    Code { len: 13568, fnv: 0xc0e7_c268_6457_4e65, from: 0x2c4, to: 0x2c8, every_host: true, words: &[0xBE82_043C] },
    Code { len: 13568, fnv: 0xc0e7_c268_6457_4e65, from: 0x2cc, to: 0x2d0, every_host: true, words: &[0xBE82_043C] },
    Code { len: 13568, fnv: 0xc0e7_c268_6457_4e65, from: 0x12f0, to: 0x12f4, every_host: true, words: &[0xBE82_043C] },
    Code { len: 13568, fnv: 0xc0e7_c268_6457_4e65, from: 0x12f8, to: 0x12fc, every_host: true, words: &[0xBE82_043C] },
    Code { len: 13568, fnv: 0x3a3c_7178_5ff8_9f08, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_043C] },
    Code { len: 13568, fnv: 0x3a3c_7178_5ff8_9f08, from: 0x2c4, to: 0x2c8, every_host: true, words: &[0xBE82_043C] },
    Code { len: 13568, fnv: 0x3a3c_7178_5ff8_9f08, from: 0x2cc, to: 0x2d0, every_host: true, words: &[0xBE82_043C] },
    Code { len: 13568, fnv: 0x3a3c_7178_5ff8_9f08, from: 0x12f0, to: 0x12f4, every_host: true, words: &[0xBE82_043C] },
    Code { len: 13568, fnv: 0x3a3c_7178_5ff8_9f08, from: 0x12f8, to: 0x12fc, every_host: true, words: &[0xBE82_043C] },
    Code { len: 13568, fnv: 0x26ef_1889_7281_d550, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_043C] },
    Code { len: 13568, fnv: 0x26ef_1889_7281_d550, from: 0x2c4, to: 0x2c8, every_host: true, words: &[0xBE82_043C] },
    Code { len: 13568, fnv: 0x26ef_1889_7281_d550, from: 0x2cc, to: 0x2d0, every_host: true, words: &[0xBE82_043C] },
    Code { len: 13568, fnv: 0x26ef_1889_7281_d550, from: 0x12f0, to: 0x12f4, every_host: true, words: &[0xBE82_043C] },
    Code { len: 13568, fnv: 0x26ef_1889_7281_d550, from: 0x12f8, to: 0x12fc, every_host: true, words: &[0xBE82_043C] },
    Code { len: 13568, fnv: 0x4574_40da_3766_3180, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_043C] },
    Code { len: 13568, fnv: 0x4574_40da_3766_3180, from: 0x2c4, to: 0x2c8, every_host: true, words: &[0xBE82_043C] },
    Code { len: 13568, fnv: 0x4574_40da_3766_3180, from: 0x2cc, to: 0x2d0, every_host: true, words: &[0xBE82_043C] },
    Code { len: 13568, fnv: 0x4574_40da_3766_3180, from: 0x12f0, to: 0x12f4, every_host: true, words: &[0xBE82_043C] },
    Code { len: 13568, fnv: 0x4574_40da_3766_3180, from: 0x12f8, to: 0x12fc, every_host: true, words: &[0xBE82_043C] },
    Code { len: 13568, fnv: 0x88fd_a2c3_9446_6b3c, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_043C] },
    Code { len: 13568, fnv: 0x88fd_a2c3_9446_6b3c, from: 0x2c4, to: 0x2c8, every_host: true, words: &[0xBE82_043C] },
    Code { len: 13568, fnv: 0x88fd_a2c3_9446_6b3c, from: 0x2cc, to: 0x2d0, every_host: true, words: &[0xBE82_043C] },
    Code { len: 13568, fnv: 0x88fd_a2c3_9446_6b3c, from: 0x12f0, to: 0x12f4, every_host: true, words: &[0xBE82_043C] },
    Code { len: 13568, fnv: 0x88fd_a2c3_9446_6b3c, from: 0x12f8, to: 0x12fc, every_host: true, words: &[0xBE82_043C] },
    Code { len: 22016, fnv: 0x598a_1550_a398_571b, from: 0x234, to: 0x238, every_host: true, words: &[0xBE82_0440] },
    Code { len: 22016, fnv: 0x598a_1550_a398_571b, from: 0x23c, to: 0x240, every_host: true, words: &[0xBE82_0440] },
    Code { len: 22016, fnv: 0x598a_1550_a398_571b, from: 0x2a8, to: 0x2ac, every_host: true, words: &[0xBE82_0440] },
    Code { len: 22016, fnv: 0xd105_5ece_ce38_5c38, from: 0x234, to: 0x238, every_host: true, words: &[0xBE82_0440] },
    Code { len: 22016, fnv: 0xd105_5ece_ce38_5c38, from: 0x23c, to: 0x240, every_host: true, words: &[0xBE82_0440] },
    Code { len: 22016, fnv: 0xd105_5ece_ce38_5c38, from: 0x2a8, to: 0x2ac, every_host: true, words: &[0xBE82_0440] },
    Code { len: 21440, fnv: 0x681f_3e44_dfe4_043f, from: 0x234, to: 0x238, every_host: true, words: &[0xBE82_0440] },
    Code { len: 21440, fnv: 0x681f_3e44_dfe4_043f, from: 0x23c, to: 0x240, every_host: true, words: &[0xBE82_0440] },
    Code { len: 21440, fnv: 0x681f_3e44_dfe4_043f, from: 0x2a8, to: 0x2ac, every_host: true, words: &[0xBE82_0440] },
    Code { len: 21440, fnv: 0xbef4_7220_b72a_613e, from: 0x234, to: 0x238, every_host: true, words: &[0xBE82_0440] },
    Code { len: 21440, fnv: 0xbef4_7220_b72a_613e, from: 0x23c, to: 0x240, every_host: true, words: &[0xBE82_0440] },
    Code { len: 21440, fnv: 0xbef4_7220_b72a_613e, from: 0x2a8, to: 0x2ac, every_host: true, words: &[0xBE82_0440] },
    Code { len: 22144, fnv: 0x7219_4dda_5407_124c, from: 0x234, to: 0x238, every_host: true, words: &[0xBE82_0440] },
    Code { len: 22144, fnv: 0x7219_4dda_5407_124c, from: 0x23c, to: 0x240, every_host: true, words: &[0xBE82_0440] },
    Code { len: 22144, fnv: 0x7219_4dda_5407_124c, from: 0x2a8, to: 0x2ac, every_host: true, words: &[0xBE82_0440] },
    Code { len: 22144, fnv: 0x94ee_a94c_99f6_1e99, from: 0x234, to: 0x238, every_host: true, words: &[0xBE82_0440] },
    Code { len: 22144, fnv: 0x94ee_a94c_99f6_1e99, from: 0x23c, to: 0x240, every_host: true, words: &[0xBE82_0440] },
    Code { len: 22144, fnv: 0x94ee_a94c_99f6_1e99, from: 0x2a8, to: 0x2ac, every_host: true, words: &[0xBE82_0440] },
    Code { len: 23104, fnv: 0xe67e_c807_6f65_0392, from: 0x36c, to: 0x370, every_host: true, words: &[0xBE82_041A] },
    Code { len: 23104, fnv: 0xe67e_c807_6f65_0392, from: 0x374, to: 0x378, every_host: true, words: &[0xBE82_041A] },
    Code { len: 23104, fnv: 0xe67e_c807_6f65_0392, from: 0x3e0, to: 0x3e4, every_host: true, words: &[0xBE82_041A] },
    Code { len: 23680, fnv: 0x0130_1163_08b2_b875, from: 0x36c, to: 0x370, every_host: true, words: &[0xBE82_041A] },
    Code { len: 23680, fnv: 0x0130_1163_08b2_b875, from: 0x374, to: 0x378, every_host: true, words: &[0xBE82_041A] },
    Code { len: 23680, fnv: 0x0130_1163_08b2_b875, from: 0x3e0, to: 0x3e4, every_host: true, words: &[0xBE82_041A] },
    Code { len: 21376, fnv: 0xeab4_1c59_0e3a_33f5, from: 0x234, to: 0x238, every_host: true, words: &[0xBE82_0444] },
    Code { len: 21376, fnv: 0xeab4_1c59_0e3a_33f5, from: 0x23c, to: 0x240, every_host: true, words: &[0xBE82_0444] },
    Code { len: 21376, fnv: 0xeab4_1c59_0e3a_33f5, from: 0x2a8, to: 0x2ac, every_host: true, words: &[0xBE82_0444] },
    Code { len: 21376, fnv: 0xec05_ee4f_0dd5_ff64, from: 0x234, to: 0x238, every_host: true, words: &[0xBE82_0444] },
    Code { len: 21376, fnv: 0xec05_ee4f_0dd5_ff64, from: 0x23c, to: 0x240, every_host: true, words: &[0xBE82_0444] },
    Code { len: 21376, fnv: 0xec05_ee4f_0dd5_ff64, from: 0x2a8, to: 0x2ac, every_host: true, words: &[0xBE82_0444] },
    Code { len: 21440, fnv: 0xd342_4465_8238_de89, from: 0x234, to: 0x238, every_host: true, words: &[0xBE82_0440] },
    Code { len: 21440, fnv: 0xd342_4465_8238_de89, from: 0x23c, to: 0x240, every_host: true, words: &[0xBE82_0440] },
    Code { len: 21440, fnv: 0xd342_4465_8238_de89, from: 0x2a8, to: 0x2ac, every_host: true, words: &[0xBE82_0440] },
    Code { len: 21440, fnv: 0xafda_0d8f_e66c_4281, from: 0x234, to: 0x238, every_host: true, words: &[0xBE82_0440] },
    Code { len: 21440, fnv: 0xafda_0d8f_e66c_4281, from: 0x23c, to: 0x240, every_host: true, words: &[0xBE82_0440] },
    Code { len: 21440, fnv: 0xafda_0d8f_e66c_4281, from: 0x2a8, to: 0x2ac, every_host: true, words: &[0xBE82_0440] },
    Code { len: 21248, fnv: 0x1fb2_68bb_4b42_b191, from: 0x234, to: 0x238, every_host: true, words: &[0xBE82_0440] },
    Code { len: 21248, fnv: 0x1fb2_68bb_4b42_b191, from: 0x23c, to: 0x240, every_host: true, words: &[0xBE82_0440] },
    Code { len: 21248, fnv: 0x1fb2_68bb_4b42_b191, from: 0x2a8, to: 0x2ac, every_host: true, words: &[0xBE82_0440] },
    Code { len: 21248, fnv: 0x679c_ab8d_0cde_4483, from: 0x234, to: 0x238, every_host: true, words: &[0xBE82_0440] },
    Code { len: 21248, fnv: 0x679c_ab8d_0cde_4483, from: 0x23c, to: 0x240, every_host: true, words: &[0xBE82_0440] },
    Code { len: 21248, fnv: 0x679c_ab8d_0cde_4483, from: 0x2a8, to: 0x2ac, every_host: true, words: &[0xBE82_0440] },
    Code { len: 11584, fnv: 0x4354_f7e3_ed97_0e18, from: 0x2b0, to: 0x2b4, every_host: true, words: &[0xBE86_0450] },
    Code { len: 18752, fnv: 0xd1b6_31d1_407a_8099, from: 0x14c, to: 0x150, every_host: true, words: &[0xBE80_043C] },
    Code { len: 18752, fnv: 0xf53a_9779_485b_0445, from: 0x14c, to: 0x150, every_host: true, words: &[0xBE80_043C] },
    Code { len: 23680, fnv: 0x2ba9_b67f_eccf_5852, from: 0x14c, to: 0x150, every_host: true, words: &[0xBE80_043C] },
    Code { len: 23680, fnv: 0x50ab_06e6_f1c8_0f38, from: 0x14c, to: 0x150, every_host: true, words: &[0xBE80_043C] },
    Code { len: 19712, fnv: 0xee91_021c_33ea_cf78, from: 0x14c, to: 0x150, every_host: true, words: &[0xBE80_043C] },
    Code { len: 19712, fnv: 0x337a_9d69_39fe_579f, from: 0x14c, to: 0x150, every_host: true, words: &[0xBE80_043C] },
    Code { len: 20096, fnv: 0x9216_bd3f_6130_1589, from: 0x14c, to: 0x150, every_host: true, words: &[0xBE80_0440] },
    Code { len: 20096, fnv: 0xcbc1_2cf6_bf81_6774, from: 0x14c, to: 0x150, every_host: true, words: &[0xBE80_0440] },
    Code { len: 19776, fnv: 0x988c_f6d0_284f_1f25, from: 0x14c, to: 0x150, every_host: true, words: &[0xBE80_043C] },
    Code { len: 19776, fnv: 0xbf3b_223a_81d9_99e5, from: 0x14c, to: 0x150, every_host: true, words: &[0xBE80_043C] },
    Code { len: 11584, fnv: 0x3328_e27c_1a3c_4b60, from: 0x2b0, to: 0x2b4, every_host: true, words: &[0xBE86_0450] },
    Code { len: 19328, fnv: 0x8ab1_5588_1fc1_90e0, from: 0x14c, to: 0x150, every_host: true, words: &[0xBE80_0440] },
    Code { len: 19328, fnv: 0x6307_d3cf_2bae_2c3a, from: 0x14c, to: 0x150, every_host: true, words: &[0xBE80_0440] },
    Code { len: 20608, fnv: 0x969a_b9a4_3506_4dc5, from: 0x14c, to: 0x150, every_host: true, words: &[0xBE80_043C] },
    Code { len: 20608, fnv: 0x7e29_ca4a_e87c_f5e5, from: 0x14c, to: 0x150, every_host: true, words: &[0xBE80_043C] },
    Code { len: 18560, fnv: 0x8971_e100_7ae9_d353, from: 0x14c, to: 0x150, every_host: true, words: &[0xBE80_043C] },
    Code { len: 18560, fnv: 0xcc19_a5fb_2f9d_b831, from: 0x14c, to: 0x150, every_host: true, words: &[0xBE80_043C] },
    Code { len: 11456, fnv: 0x0fc5_545b_d848_0133, from: 0x2b0, to: 0x2b4, every_host: true, words: &[0xBE86_0454] },
    Code { len: 19456, fnv: 0xf75d_5b15_870b_6911, from: 0x14c, to: 0x150, every_host: true, words: &[0xBE80_0440] },
    Code { len: 19456, fnv: 0xf5f3_481c_cee8_cdd6, from: 0x14c, to: 0x150, every_host: true, words: &[0xBE80_0440] },
    Code { len: 19840, fnv: 0x1e8c_1131_08f4_fd60, from: 0x14c, to: 0x150, every_host: true, words: &[0xBE80_043C] },
    Code { len: 19840, fnv: 0x606d_065c_a738_65b1, from: 0x14c, to: 0x150, every_host: true, words: &[0xBE80_043C] },
    Code { len: 20032, fnv: 0xc9cd_40fb_c4b1_b606, from: 0x14c, to: 0x150, every_host: true, words: &[0xBE80_043C] },
    Code { len: 20032, fnv: 0x4b97_a91f_f183_15b7, from: 0x14c, to: 0x150, every_host: true, words: &[0xBE80_043C] },
    Code { len: 10496, fnv: 0x6cce_9ce6_a8bc_b630, from: 0x2b0, to: 0x2b4, every_host: true, words: &[0xBE86_0448] },
    Code { len: 19328, fnv: 0x6b4b_6213_90db_96f5, from: 0x14c, to: 0x150, every_host: true, words: &[0xBE80_0440] },
    Code { len: 19328, fnv: 0xc97d_38eb_088e_29e4, from: 0x14c, to: 0x150, every_host: true, words: &[0xBE80_0440] },
    Code { len: 18560, fnv: 0xed5f_c6cb_c9b3_25b4, from: 0x14c, to: 0x150, every_host: true, words: &[0xBE80_043C] },
    Code { len: 18560, fnv: 0x0d46_d854_3771_709b, from: 0x14c, to: 0x150, every_host: true, words: &[0xBE80_043C] },
    Code { len: 11648, fnv: 0x6758_28de_e210_c923, from: 0x2d0, to: 0x2d4, every_host: true, words: &[0xBE86_0460] },
    Code { len: 19712, fnv: 0xda4b_cd40_7b83_a039, from: 0x14c, to: 0x150, every_host: true, words: &[0xBE80_043C] },
    Code { len: 19712, fnv: 0x5123_15a6_b0ab_6997, from: 0x14c, to: 0x150, every_host: true, words: &[0xBE80_043C] },
    Code { len: 19776, fnv: 0xf457_4cfa_b9ab_7fa3, from: 0x14c, to: 0x150, every_host: true, words: &[0xBE80_043C] },
    Code { len: 19776, fnv: 0x769e_0e13_5c59_ffb8, from: 0x14c, to: 0x150, every_host: true, words: &[0xBE80_043C] },
    Code { len: 19648, fnv: 0x2494_b6ec_b939_c30e, from: 0x14c, to: 0x150, every_host: true, words: &[0xBE80_043C] },
    Code { len: 19648, fnv: 0x149a_8599_583f_eb57, from: 0x14c, to: 0x150, every_host: true, words: &[0xBE80_043C] },
    Code { len: 13824, fnv: 0xb40a_9af3_c1aa_91af, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_043C] },
    Code { len: 13824, fnv: 0xb40a_9af3_c1aa_91af, from: 0x2e8, to: 0x2ec, every_host: true, words: &[0xBE82_043C] },
    Code { len: 13824, fnv: 0xb40a_9af3_c1aa_91af, from: 0x2f0, to: 0x2f4, every_host: true, words: &[0xBE82_043C] },
    Code { len: 13824, fnv: 0xb40a_9af3_c1aa_91af, from: 0x1330, to: 0x1334, every_host: true, words: &[0xBE82_043C] },
    Code { len: 13824, fnv: 0xb40a_9af3_c1aa_91af, from: 0x1338, to: 0x133c, every_host: true, words: &[0xBE82_043C] },
    Code { len: 13824, fnv: 0xe0e1_a4c2_f50f_68be, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_043C] },
    Code { len: 13824, fnv: 0xe0e1_a4c2_f50f_68be, from: 0x2e8, to: 0x2ec, every_host: true, words: &[0xBE82_043C] },
    Code { len: 13824, fnv: 0xe0e1_a4c2_f50f_68be, from: 0x2f0, to: 0x2f4, every_host: true, words: &[0xBE82_043C] },
    Code { len: 13824, fnv: 0xe0e1_a4c2_f50f_68be, from: 0x1330, to: 0x1334, every_host: true, words: &[0xBE82_043C] },
    Code { len: 13824, fnv: 0xe0e1_a4c2_f50f_68be, from: 0x1338, to: 0x133c, every_host: true, words: &[0xBE82_043C] },
    Code { len: 13824, fnv: 0xb0bc_72e4_02bd_26a1, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_043C] },
    Code { len: 13824, fnv: 0xb0bc_72e4_02bd_26a1, from: 0x2e8, to: 0x2ec, every_host: true, words: &[0xBE82_043C] },
    Code { len: 13824, fnv: 0xb0bc_72e4_02bd_26a1, from: 0x2f0, to: 0x2f4, every_host: true, words: &[0xBE82_043C] },
    Code { len: 13824, fnv: 0xb0bc_72e4_02bd_26a1, from: 0x1330, to: 0x1334, every_host: true, words: &[0xBE82_043C] },
    Code { len: 13824, fnv: 0xb0bc_72e4_02bd_26a1, from: 0x1338, to: 0x133c, every_host: true, words: &[0xBE82_043C] },
    Code { len: 13824, fnv: 0x4eb6_99ac_9928_5a52, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_043C] },
    Code { len: 13824, fnv: 0x4eb6_99ac_9928_5a52, from: 0x2e8, to: 0x2ec, every_host: true, words: &[0xBE82_043C] },
    Code { len: 13824, fnv: 0x4eb6_99ac_9928_5a52, from: 0x2f0, to: 0x2f4, every_host: true, words: &[0xBE82_043C] },
    Code { len: 13824, fnv: 0x4eb6_99ac_9928_5a52, from: 0x1330, to: 0x1334, every_host: true, words: &[0xBE82_043C] },
    Code { len: 13824, fnv: 0x4eb6_99ac_9928_5a52, from: 0x1338, to: 0x133c, every_host: true, words: &[0xBE82_043C] },
    Code { len: 13824, fnv: 0xecc1_14bf_71ab_a7cd, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_043C] },
    Code { len: 13824, fnv: 0xecc1_14bf_71ab_a7cd, from: 0x2e8, to: 0x2ec, every_host: true, words: &[0xBE82_043C] },
    Code { len: 13824, fnv: 0xecc1_14bf_71ab_a7cd, from: 0x2f0, to: 0x2f4, every_host: true, words: &[0xBE82_043C] },
    Code { len: 13824, fnv: 0xecc1_14bf_71ab_a7cd, from: 0x1330, to: 0x1334, every_host: true, words: &[0xBE82_043C] },
    Code { len: 13824, fnv: 0xecc1_14bf_71ab_a7cd, from: 0x1338, to: 0x133c, every_host: true, words: &[0xBE82_043C] },
    Code { len: 13824, fnv: 0xee9e_93dc_f437_871d, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_043C] },
    Code { len: 13824, fnv: 0xee9e_93dc_f437_871d, from: 0x2e8, to: 0x2ec, every_host: true, words: &[0xBE82_043C] },
    Code { len: 13824, fnv: 0xee9e_93dc_f437_871d, from: 0x2f0, to: 0x2f4, every_host: true, words: &[0xBE82_043C] },
    Code { len: 13824, fnv: 0xee9e_93dc_f437_871d, from: 0x1330, to: 0x1334, every_host: true, words: &[0xBE82_043C] },
    Code { len: 13824, fnv: 0xee9e_93dc_f437_871d, from: 0x1338, to: 0x133c, every_host: true, words: &[0xBE82_043C] },
    Code { len: 13824, fnv: 0x5d1a_5de1_8bd3_b97c, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_043C] },
    Code { len: 13824, fnv: 0x5d1a_5de1_8bd3_b97c, from: 0x2e8, to: 0x2ec, every_host: true, words: &[0xBE82_043C] },
    Code { len: 13824, fnv: 0x5d1a_5de1_8bd3_b97c, from: 0x2f0, to: 0x2f4, every_host: true, words: &[0xBE82_043C] },
    Code { len: 13824, fnv: 0x5d1a_5de1_8bd3_b97c, from: 0x1330, to: 0x1334, every_host: true, words: &[0xBE82_043C] },
    Code { len: 13824, fnv: 0x5d1a_5de1_8bd3_b97c, from: 0x1338, to: 0x133c, every_host: true, words: &[0xBE82_043C] },
    Code { len: 13824, fnv: 0xd26b_89ee_9415_2cf2, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_043C] },
    Code { len: 13824, fnv: 0xd26b_89ee_9415_2cf2, from: 0x2e8, to: 0x2ec, every_host: true, words: &[0xBE82_043C] },
    Code { len: 13824, fnv: 0xd26b_89ee_9415_2cf2, from: 0x2f0, to: 0x2f4, every_host: true, words: &[0xBE82_043C] },
    Code { len: 13824, fnv: 0xd26b_89ee_9415_2cf2, from: 0x1330, to: 0x1334, every_host: true, words: &[0xBE82_043C] },
    Code { len: 13824, fnv: 0xd26b_89ee_9415_2cf2, from: 0x1338, to: 0x133c, every_host: true, words: &[0xBE82_043C] },
    Code { len: 13824, fnv: 0x84a7_e358_b3b5_9ff5, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_043C] },
    Code { len: 13824, fnv: 0x84a7_e358_b3b5_9ff5, from: 0x2e8, to: 0x2ec, every_host: true, words: &[0xBE82_043C] },
    Code { len: 13824, fnv: 0x84a7_e358_b3b5_9ff5, from: 0x2f0, to: 0x2f4, every_host: true, words: &[0xBE82_043C] },
    Code { len: 13824, fnv: 0x84a7_e358_b3b5_9ff5, from: 0x1330, to: 0x1334, every_host: true, words: &[0xBE82_043C] },
    Code { len: 13824, fnv: 0x84a7_e358_b3b5_9ff5, from: 0x1338, to: 0x133c, every_host: true, words: &[0xBE82_043C] },
    Code { len: 13824, fnv: 0xf825_b601_74b0_043d, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_043C] },
    Code { len: 13824, fnv: 0xf825_b601_74b0_043d, from: 0x2e8, to: 0x2ec, every_host: true, words: &[0xBE82_043C] },
    Code { len: 13824, fnv: 0xf825_b601_74b0_043d, from: 0x2f0, to: 0x2f4, every_host: true, words: &[0xBE82_043C] },
    Code { len: 13824, fnv: 0xf825_b601_74b0_043d, from: 0x1330, to: 0x1334, every_host: true, words: &[0xBE82_043C] },
    Code { len: 13824, fnv: 0xf825_b601_74b0_043d, from: 0x1338, to: 0x133c, every_host: true, words: &[0xBE82_043C] },
    Code { len: 14080, fnv: 0xedbe_1102_b4bf_a144, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_0438] },
    Code { len: 14080, fnv: 0xedbe_1102_b4bf_a144, from: 0x2e8, to: 0x2ec, every_host: true, words: &[0xBE82_0438] },
    Code { len: 14080, fnv: 0xedbe_1102_b4bf_a144, from: 0x2f0, to: 0x2f4, every_host: true, words: &[0xBE82_0438] },
    Code { len: 14080, fnv: 0xedbe_1102_b4bf_a144, from: 0x1320, to: 0x1324, every_host: true, words: &[0xBE82_0438] },
    Code { len: 14080, fnv: 0xedbe_1102_b4bf_a144, from: 0x1328, to: 0x132c, every_host: true, words: &[0xBE82_0438] },
    Code { len: 14080, fnv: 0x000a_5200_1558_4ac2, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_0438] },
    Code { len: 14080, fnv: 0x000a_5200_1558_4ac2, from: 0x2e8, to: 0x2ec, every_host: true, words: &[0xBE82_0438] },
    Code { len: 14080, fnv: 0x000a_5200_1558_4ac2, from: 0x2f0, to: 0x2f4, every_host: true, words: &[0xBE82_0438] },
    Code { len: 14080, fnv: 0x000a_5200_1558_4ac2, from: 0x1320, to: 0x1324, every_host: true, words: &[0xBE82_0438] },
    Code { len: 14080, fnv: 0x000a_5200_1558_4ac2, from: 0x1328, to: 0x132c, every_host: true, words: &[0xBE82_0438] },
    Code { len: 26048, fnv: 0x29c8_fe89_8946_8005, from: 0x288, to: 0x28c, every_host: true, words: &[0xBE82_0440] },
    Code { len: 26048, fnv: 0x29c8_fe89_8946_8005, from: 0x290, to: 0x294, every_host: true, words: &[0xBE82_0440] },
    Code { len: 26048, fnv: 0x29c8_fe89_8946_8005, from: 0x2fc, to: 0x300, every_host: true, words: &[0xBE82_0440] },
    Code { len: 26048, fnv: 0xcc6e_6522_37cc_6d26, from: 0x288, to: 0x28c, every_host: true, words: &[0xBE82_0440] },
    Code { len: 26048, fnv: 0xcc6e_6522_37cc_6d26, from: 0x290, to: 0x294, every_host: true, words: &[0xBE82_0440] },
    Code { len: 26048, fnv: 0xcc6e_6522_37cc_6d26, from: 0x2fc, to: 0x300, every_host: true, words: &[0xBE82_0440] },
    Code { len: 25344, fnv: 0x6d1d_c564_e6ae_3e55, from: 0x288, to: 0x28c, every_host: true, words: &[0xBE82_0444] },
    Code { len: 25344, fnv: 0x6d1d_c564_e6ae_3e55, from: 0x290, to: 0x294, every_host: true, words: &[0xBE82_0444] },
    Code { len: 25344, fnv: 0x6d1d_c564_e6ae_3e55, from: 0x2fc, to: 0x300, every_host: true, words: &[0xBE82_0444] },
    Code { len: 25344, fnv: 0xe573_de5d_2172_f1b6, from: 0x288, to: 0x28c, every_host: true, words: &[0xBE82_0444] },
    Code { len: 25344, fnv: 0xe573_de5d_2172_f1b6, from: 0x290, to: 0x294, every_host: true, words: &[0xBE82_0444] },
    Code { len: 25344, fnv: 0xe573_de5d_2172_f1b6, from: 0x2fc, to: 0x300, every_host: true, words: &[0xBE82_0444] },
    Code { len: 26048, fnv: 0x4ba6_2104_1584_f2f1, from: 0x288, to: 0x28c, every_host: true, words: &[0xBE82_0444] },
    Code { len: 26048, fnv: 0x4ba6_2104_1584_f2f1, from: 0x290, to: 0x294, every_host: true, words: &[0xBE82_0444] },
    Code { len: 26048, fnv: 0x4ba6_2104_1584_f2f1, from: 0x2fc, to: 0x300, every_host: true, words: &[0xBE82_0444] },
    Code { len: 26048, fnv: 0x451c_2891_15a6_9827, from: 0x288, to: 0x28c, every_host: true, words: &[0xBE82_0444] },
    Code { len: 26048, fnv: 0x451c_2891_15a6_9827, from: 0x290, to: 0x294, every_host: true, words: &[0xBE82_0444] },
    Code { len: 26048, fnv: 0x451c_2891_15a6_9827, from: 0x2fc, to: 0x300, every_host: true, words: &[0xBE82_0444] },
    Code { len: 25152, fnv: 0x39b0_c6d0_8b0b_c7b1, from: 0x288, to: 0x28c, every_host: true, words: &[0xBE82_0444] },
    Code { len: 25152, fnv: 0x39b0_c6d0_8b0b_c7b1, from: 0x290, to: 0x294, every_host: true, words: &[0xBE82_0444] },
    Code { len: 25152, fnv: 0x39b0_c6d0_8b0b_c7b1, from: 0x2fc, to: 0x300, every_host: true, words: &[0xBE82_0444] },
    Code { len: 25152, fnv: 0xfa7b_8a4e_ee20_4ea8, from: 0x288, to: 0x28c, every_host: true, words: &[0xBE82_0444] },
    Code { len: 25152, fnv: 0xfa7b_8a4e_ee20_4ea8, from: 0x290, to: 0x294, every_host: true, words: &[0xBE82_0444] },
    Code { len: 25152, fnv: 0xfa7b_8a4e_ee20_4ea8, from: 0x2fc, to: 0x300, every_host: true, words: &[0xBE82_0444] },
    Code { len: 25280, fnv: 0xb902_6372_70b9_384c, from: 0x288, to: 0x28c, every_host: true, words: &[0xBE82_0440] },
    Code { len: 25280, fnv: 0xb902_6372_70b9_384c, from: 0x290, to: 0x294, every_host: true, words: &[0xBE82_0440] },
    Code { len: 25280, fnv: 0xb902_6372_70b9_384c, from: 0x2fc, to: 0x300, every_host: true, words: &[0xBE82_0440] },
    Code { len: 25280, fnv: 0x5281_6286_7bf8_e732, from: 0x288, to: 0x28c, every_host: true, words: &[0xBE82_0440] },
    Code { len: 25280, fnv: 0x5281_6286_7bf8_e732, from: 0x290, to: 0x294, every_host: true, words: &[0xBE82_0440] },
    Code { len: 25280, fnv: 0x5281_6286_7bf8_e732, from: 0x2fc, to: 0x300, every_host: true, words: &[0xBE82_0440] },
    Code { len: 24960, fnv: 0xb619_87a8_5c73_960b, from: 0x288, to: 0x28c, every_host: true, words: &[0xBE82_0440] },
    Code { len: 24960, fnv: 0xb619_87a8_5c73_960b, from: 0x290, to: 0x294, every_host: true, words: &[0xBE82_0440] },
    Code { len: 24960, fnv: 0xb619_87a8_5c73_960b, from: 0x2fc, to: 0x300, every_host: true, words: &[0xBE82_0440] },
    Code { len: 24960, fnv: 0x2712_52ab_00c7_4a36, from: 0x288, to: 0x28c, every_host: true, words: &[0xBE82_0440] },
    Code { len: 24960, fnv: 0x2712_52ab_00c7_4a36, from: 0x290, to: 0x294, every_host: true, words: &[0xBE82_0440] },
    Code { len: 24960, fnv: 0x2712_52ab_00c7_4a36, from: 0x2fc, to: 0x300, every_host: true, words: &[0xBE82_0440] },
    Code { len: 47680, fnv: 0xb817_838e_44f8_61fd, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE86_0444] },
    Code { len: 47680, fnv: 0xb817_838e_44f8_61fd, from: 0x224, to: 0x228, every_host: true, words: &[0xBE82_0444] },
    Code { len: 47680, fnv: 0xb817_838e_44f8_61fd, from: 0x22c, to: 0x230, every_host: true, words: &[0xBE82_0444] },
    Code { len: 47680, fnv: 0xb817_838e_44f8_61fd, from: 0x330, to: 0x334, every_host: true, words: &[0xBE82_0444] },
    Code { len: 47680, fnv: 0xb817_838e_44f8_61fd, from: 0x338, to: 0x33c, every_host: true, words: &[0xBE82_0444] },
    Code { len: 47680, fnv: 0xb817_838e_44f8_61fd, from: 0x3714, to: 0x3718, every_host: true, words: &[0xBE84_0444] },
    Code { len: 47680, fnv: 0xb817_838e_44f8_61fd, from: 0x371c, to: 0x3720, every_host: true, words: &[0xBE84_0444] },
    Code { len: 47680, fnv: 0xe596_dc3a_79d2_de7b, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE86_0444] },
    Code { len: 47680, fnv: 0xe596_dc3a_79d2_de7b, from: 0x224, to: 0x228, every_host: true, words: &[0xBE82_0444] },
    Code { len: 47680, fnv: 0xe596_dc3a_79d2_de7b, from: 0x22c, to: 0x230, every_host: true, words: &[0xBE82_0444] },
    Code { len: 47680, fnv: 0xe596_dc3a_79d2_de7b, from: 0x330, to: 0x334, every_host: true, words: &[0xBE82_0444] },
    Code { len: 47680, fnv: 0xe596_dc3a_79d2_de7b, from: 0x338, to: 0x33c, every_host: true, words: &[0xBE82_0444] },
    Code { len: 47680, fnv: 0xe596_dc3a_79d2_de7b, from: 0x3714, to: 0x3718, every_host: true, words: &[0xBE84_0444] },
    Code { len: 47680, fnv: 0xe596_dc3a_79d2_de7b, from: 0x371c, to: 0x3720, every_host: true, words: &[0xBE84_0444] },
    Code { len: 46208, fnv: 0xb26b_bc3c_5eed_c2b0, from: 0xbc, to: 0xc0, every_host: true, words: &[0xBE82_043C] },
    Code { len: 46208, fnv: 0xb26b_bc3c_5eed_c2b0, from: 0x12c, to: 0x130, every_host: true, words: &[0xBE82_043C] },
    Code { len: 46208, fnv: 0xb26b_bc3c_5eed_c2b0, from: 0x378, to: 0x37c, every_host: true, words: &[0xBE82_043C] },
    Code { len: 46208, fnv: 0x2b0d_3201_d97d_c3d9, from: 0xbc, to: 0xc0, every_host: true, words: &[0xBE82_043C] },
    Code { len: 46208, fnv: 0x2b0d_3201_d97d_c3d9, from: 0x12c, to: 0x130, every_host: true, words: &[0xBE82_043C] },
    Code { len: 46208, fnv: 0x2b0d_3201_d97d_c3d9, from: 0x378, to: 0x37c, every_host: true, words: &[0xBE82_043C] },
    Code { len: 48000, fnv: 0x02bd_9f84_be58_9b6d, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_043C] },
    Code { len: 48000, fnv: 0xf42e_4200_4690_7447, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_043C] },
    Code { len: 47360, fnv: 0x62a8_45a1_5cf7_526d, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_0440] },
    Code { len: 47360, fnv: 0xf163_828d_5461_8cff, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_0440] },
    Code { len: 42944, fnv: 0x1fd1_31d6_4d0a_56ac, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_0440] },
    Code { len: 42944, fnv: 0x143a_d915_3738_d6c6, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_0440] },
    Code { len: 47424, fnv: 0x2355_1091_0be0_66b9, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_043C] },
    Code { len: 47424, fnv: 0x3cbc_6918_46c6_257e, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_043C] },
    Code { len: 42816, fnv: 0x55c6_26a0_9d07_20b4, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_0440] },
    Code { len: 42816, fnv: 0x4a80_3934_b44a_27e0, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_0440] },
    Code { len: 46208, fnv: 0xc2be_90e6_dfb2_c848, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_0440] },
    Code { len: 46208, fnv: 0x3eb8_bd15_20eb_de4d, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_0440] },
    Code { len: 43072, fnv: 0x714e_659b_f1d7_4bed, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_0440] },
    Code { len: 43072, fnv: 0x2b80_2b65_3bf1_facc, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_0440] },
    Code { len: 46080, fnv: 0x950f_0365_8426_2c38, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_043C] },
    Code { len: 46080, fnv: 0x617b_b72c_0dc2_19c6, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_043C] },
    Code { len: 46720, fnv: 0xe10f_63ea_f2c3_db7b, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE86_0444] },
    Code { len: 46720, fnv: 0xe10f_63ea_f2c3_db7b, from: 0x224, to: 0x228, every_host: true, words: &[0xBE82_0444] },
    Code { len: 46720, fnv: 0xe10f_63ea_f2c3_db7b, from: 0x22c, to: 0x230, every_host: true, words: &[0xBE82_0444] },
    Code { len: 46720, fnv: 0xe10f_63ea_f2c3_db7b, from: 0x330, to: 0x334, every_host: true, words: &[0xBE82_0444] },
    Code { len: 46720, fnv: 0xe10f_63ea_f2c3_db7b, from: 0x338, to: 0x33c, every_host: true, words: &[0xBE82_0444] },
    Code { len: 46720, fnv: 0xe10f_63ea_f2c3_db7b, from: 0x3244, to: 0x3248, every_host: true, words: &[0xBE84_0444] },
    Code { len: 46720, fnv: 0xe10f_63ea_f2c3_db7b, from: 0x324c, to: 0x3250, every_host: true, words: &[0xBE84_0444] },
    Code { len: 46720, fnv: 0x5f63_2e9a_34c1_e16f, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE86_0444] },
    Code { len: 46720, fnv: 0x5f63_2e9a_34c1_e16f, from: 0x224, to: 0x228, every_host: true, words: &[0xBE82_0444] },
    Code { len: 46720, fnv: 0x5f63_2e9a_34c1_e16f, from: 0x22c, to: 0x230, every_host: true, words: &[0xBE82_0444] },
    Code { len: 46720, fnv: 0x5f63_2e9a_34c1_e16f, from: 0x330, to: 0x334, every_host: true, words: &[0xBE82_0444] },
    Code { len: 46720, fnv: 0x5f63_2e9a_34c1_e16f, from: 0x338, to: 0x33c, every_host: true, words: &[0xBE82_0444] },
    Code { len: 46720, fnv: 0x5f63_2e9a_34c1_e16f, from: 0x3244, to: 0x3248, every_host: true, words: &[0xBE84_0444] },
    Code { len: 46720, fnv: 0x5f63_2e9a_34c1_e16f, from: 0x324c, to: 0x3250, every_host: true, words: &[0xBE84_0444] },
    Code { len: 47872, fnv: 0xd0a2_d4a3_0237_7401, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE86_0444] },
    Code { len: 47872, fnv: 0xd0a2_d4a3_0237_7401, from: 0x224, to: 0x228, every_host: true, words: &[0xBE82_0444] },
    Code { len: 47872, fnv: 0xd0a2_d4a3_0237_7401, from: 0x22c, to: 0x230, every_host: true, words: &[0xBE82_0444] },
    Code { len: 47872, fnv: 0xd0a2_d4a3_0237_7401, from: 0x330, to: 0x334, every_host: true, words: &[0xBE82_0444] },
    Code { len: 47872, fnv: 0xd0a2_d4a3_0237_7401, from: 0x338, to: 0x33c, every_host: true, words: &[0xBE82_0444] },
    Code { len: 47872, fnv: 0xd0a2_d4a3_0237_7401, from: 0x37b4, to: 0x37b8, every_host: true, words: &[0xBE84_0444] },
    Code { len: 47872, fnv: 0xd0a2_d4a3_0237_7401, from: 0x37bc, to: 0x37c0, every_host: true, words: &[0xBE84_0444] },
    Code { len: 47872, fnv: 0x818c_fb0a_f820_8094, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE86_0444] },
    Code { len: 47872, fnv: 0x818c_fb0a_f820_8094, from: 0x224, to: 0x228, every_host: true, words: &[0xBE82_0444] },
    Code { len: 47872, fnv: 0x818c_fb0a_f820_8094, from: 0x22c, to: 0x230, every_host: true, words: &[0xBE82_0444] },
    Code { len: 47872, fnv: 0x818c_fb0a_f820_8094, from: 0x330, to: 0x334, every_host: true, words: &[0xBE82_0444] },
    Code { len: 47872, fnv: 0x818c_fb0a_f820_8094, from: 0x338, to: 0x33c, every_host: true, words: &[0xBE82_0444] },
    Code { len: 47872, fnv: 0x818c_fb0a_f820_8094, from: 0x37b4, to: 0x37b8, every_host: true, words: &[0xBE84_0444] },
    Code { len: 47872, fnv: 0x818c_fb0a_f820_8094, from: 0x37bc, to: 0x37c0, every_host: true, words: &[0xBE84_0444] },
    Code { len: 46208, fnv: 0x0b04_f906_0bb6_a4df, from: 0xbc, to: 0xc0, every_host: true, words: &[0xBE82_043C] },
    Code { len: 46208, fnv: 0x0b04_f906_0bb6_a4df, from: 0x12c, to: 0x130, every_host: true, words: &[0xBE82_043C] },
    Code { len: 46208, fnv: 0x0b04_f906_0bb6_a4df, from: 0x378, to: 0x37c, every_host: true, words: &[0xBE82_043C] },
    Code { len: 46208, fnv: 0xde02_e91d_7dbd_21c7, from: 0xbc, to: 0xc0, every_host: true, words: &[0xBE82_043C] },
    Code { len: 46208, fnv: 0xde02_e91d_7dbd_21c7, from: 0x12c, to: 0x130, every_host: true, words: &[0xBE82_043C] },
    Code { len: 46208, fnv: 0xde02_e91d_7dbd_21c7, from: 0x378, to: 0x37c, every_host: true, words: &[0xBE82_043C] },
    Code { len: 46208, fnv: 0xbc83_5617_1721_6df9, from: 0xbc, to: 0xc0, every_host: true, words: &[0xBE82_043C] },
    Code { len: 46208, fnv: 0xbc83_5617_1721_6df9, from: 0x12c, to: 0x130, every_host: true, words: &[0xBE82_043C] },
    Code { len: 46208, fnv: 0xbc83_5617_1721_6df9, from: 0x378, to: 0x37c, every_host: true, words: &[0xBE82_043C] },
    Code { len: 46208, fnv: 0x4f8b_d672_8a87_7547, from: 0xbc, to: 0xc0, every_host: true, words: &[0xBE82_043C] },
    Code { len: 46208, fnv: 0x4f8b_d672_8a87_7547, from: 0x12c, to: 0x130, every_host: true, words: &[0xBE82_043C] },
    Code { len: 46208, fnv: 0x4f8b_d672_8a87_7547, from: 0x378, to: 0x37c, every_host: true, words: &[0xBE82_043C] },
    Code { len: 48192, fnv: 0x7126_22cf_a8da_5ff1, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_043C] },
    Code { len: 48192, fnv: 0xe808_12f8_564c_8d51, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_043C] },
    Code { len: 47296, fnv: 0x2549_ea40_2edc_88a7, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_043C] },
    Code { len: 47296, fnv: 0x9916_2486_5307_7086, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_043C] },
    Code { len: 42944, fnv: 0xe982_cee2_9032_96f7, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_043C] },
    Code { len: 42944, fnv: 0x593a_a146_f19c_ae5a, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_043C] },
    Code { len: 46208, fnv: 0x412f_7cbe_bfbb_60ab, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_0440] },
    Code { len: 46208, fnv: 0x61c2_5e51_f9c4_9aaf, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_0440] },
    Code { len: 46080, fnv: 0x7c7e_501d_31ca_0952, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_043C] },
    Code { len: 46080, fnv: 0x380c_2941_ad93_2155, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_043C] },
    Code { len: 42944, fnv: 0x9742_20b5_8be9_0778, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_0440] },
    Code { len: 42944, fnv: 0xb02c_d8e1_670a_1d27, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_0440] },
    Code { len: 46976, fnv: 0x266e_3f67_91fb_9931, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE86_0444] },
    Code { len: 46976, fnv: 0x266e_3f67_91fb_9931, from: 0x224, to: 0x228, every_host: true, words: &[0xBE82_0444] },
    Code { len: 46976, fnv: 0x266e_3f67_91fb_9931, from: 0x22c, to: 0x230, every_host: true, words: &[0xBE82_0444] },
    Code { len: 46976, fnv: 0x266e_3f67_91fb_9931, from: 0x330, to: 0x334, every_host: true, words: &[0xBE82_0444] },
    Code { len: 46976, fnv: 0x266e_3f67_91fb_9931, from: 0x338, to: 0x33c, every_host: true, words: &[0xBE82_0444] },
    Code { len: 46976, fnv: 0x266e_3f67_91fb_9931, from: 0x3364, to: 0x3368, every_host: true, words: &[0xBE84_0444] },
    Code { len: 46976, fnv: 0x266e_3f67_91fb_9931, from: 0x336c, to: 0x3370, every_host: true, words: &[0xBE84_0444] },
    Code { len: 46976, fnv: 0x2885_cef4_93d1_a2fe, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE86_0444] },
    Code { len: 46976, fnv: 0x2885_cef4_93d1_a2fe, from: 0x224, to: 0x228, every_host: true, words: &[0xBE82_0444] },
    Code { len: 46976, fnv: 0x2885_cef4_93d1_a2fe, from: 0x22c, to: 0x230, every_host: true, words: &[0xBE82_0444] },
    Code { len: 46976, fnv: 0x2885_cef4_93d1_a2fe, from: 0x330, to: 0x334, every_host: true, words: &[0xBE82_0444] },
    Code { len: 46976, fnv: 0x2885_cef4_93d1_a2fe, from: 0x338, to: 0x33c, every_host: true, words: &[0xBE82_0444] },
    Code { len: 46976, fnv: 0x2885_cef4_93d1_a2fe, from: 0x3364, to: 0x3368, every_host: true, words: &[0xBE84_0444] },
    Code { len: 46976, fnv: 0x2885_cef4_93d1_a2fe, from: 0x336c, to: 0x3370, every_host: true, words: &[0xBE84_0444] },
    Code { len: 41216, fnv: 0xe1bc_f496_3207_ac05, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_043C] },
    Code { len: 41216, fnv: 0x9919_38dc_06f2_dcd0, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_043C] },
    Code { len: 46208, fnv: 0xa903_0c71_e471_bfa1, from: 0xbc, to: 0xc0, every_host: true, words: &[0xBE82_043C] },
    Code { len: 46208, fnv: 0xa903_0c71_e471_bfa1, from: 0x12c, to: 0x130, every_host: true, words: &[0xBE82_043C] },
    Code { len: 46208, fnv: 0xa903_0c71_e471_bfa1, from: 0x378, to: 0x37c, every_host: true, words: &[0xBE82_043C] },
    Code { len: 46208, fnv: 0xe8ab_5379_8d5b_df71, from: 0xbc, to: 0xc0, every_host: true, words: &[0xBE82_043C] },
    Code { len: 46208, fnv: 0xe8ab_5379_8d5b_df71, from: 0x12c, to: 0x130, every_host: true, words: &[0xBE82_043C] },
    Code { len: 46208, fnv: 0xe8ab_5379_8d5b_df71, from: 0x378, to: 0x37c, every_host: true, words: &[0xBE82_043C] },
    Code { len: 46592, fnv: 0x08be_703e_bb18_3631, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE86_0444] },
    Code { len: 46592, fnv: 0x08be_703e_bb18_3631, from: 0x224, to: 0x228, every_host: true, words: &[0xBE82_0444] },
    Code { len: 46592, fnv: 0x08be_703e_bb18_3631, from: 0x22c, to: 0x230, every_host: true, words: &[0xBE82_0444] },
    Code { len: 46592, fnv: 0x08be_703e_bb18_3631, from: 0x330, to: 0x334, every_host: true, words: &[0xBE82_0444] },
    Code { len: 46592, fnv: 0x08be_703e_bb18_3631, from: 0x338, to: 0x33c, every_host: true, words: &[0xBE82_0444] },
    Code { len: 46592, fnv: 0x08be_703e_bb18_3631, from: 0x31bc, to: 0x31c0, every_host: true, words: &[0xBE84_0444] },
    Code { len: 46592, fnv: 0x08be_703e_bb18_3631, from: 0x31c4, to: 0x31c8, every_host: true, words: &[0xBE84_0444] },
    Code { len: 46592, fnv: 0xf6c0_7800_ca88_4464, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE86_0444] },
    Code { len: 46592, fnv: 0xf6c0_7800_ca88_4464, from: 0x224, to: 0x228, every_host: true, words: &[0xBE82_0444] },
    Code { len: 46592, fnv: 0xf6c0_7800_ca88_4464, from: 0x22c, to: 0x230, every_host: true, words: &[0xBE82_0444] },
    Code { len: 46592, fnv: 0xf6c0_7800_ca88_4464, from: 0x330, to: 0x334, every_host: true, words: &[0xBE82_0444] },
    Code { len: 46592, fnv: 0xf6c0_7800_ca88_4464, from: 0x338, to: 0x33c, every_host: true, words: &[0xBE82_0444] },
    Code { len: 46592, fnv: 0xf6c0_7800_ca88_4464, from: 0x31bc, to: 0x31c0, every_host: true, words: &[0xBE84_0444] },
    Code { len: 46592, fnv: 0xf6c0_7800_ca88_4464, from: 0x31c4, to: 0x31c8, every_host: true, words: &[0xBE84_0444] },
    Code { len: 40960, fnv: 0x853d_5e0e_50aa_1181, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_043C] },
    Code { len: 40960, fnv: 0xbb3d_271f_16b3_ffce, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE82_043C] },
    Code { len: 47232, fnv: 0x1d57_ba3f_07c2_a288, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE86_0444] },
    Code { len: 47232, fnv: 0x1d57_ba3f_07c2_a288, from: 0x224, to: 0x228, every_host: true, words: &[0xBE82_0444] },
    Code { len: 47232, fnv: 0x1d57_ba3f_07c2_a288, from: 0x22c, to: 0x230, every_host: true, words: &[0xBE82_0444] },
    Code { len: 47232, fnv: 0x1d57_ba3f_07c2_a288, from: 0x330, to: 0x334, every_host: true, words: &[0xBE82_0444] },
    Code { len: 47232, fnv: 0x1d57_ba3f_07c2_a288, from: 0x338, to: 0x33c, every_host: true, words: &[0xBE82_0444] },
    Code { len: 47232, fnv: 0x1d57_ba3f_07c2_a288, from: 0x388c, to: 0x3890, every_host: true, words: &[0xBE84_0444] },
    Code { len: 47232, fnv: 0x1d57_ba3f_07c2_a288, from: 0x3894, to: 0x3898, every_host: true, words: &[0xBE84_0444] },
    Code { len: 47232, fnv: 0xca55_d0c3_e511_7599, from: 0x98, to: 0x9c, every_host: true, words: &[0xBE86_0444] },
    Code { len: 47232, fnv: 0xca55_d0c3_e511_7599, from: 0x224, to: 0x228, every_host: true, words: &[0xBE82_0444] },
    Code { len: 47232, fnv: 0xca55_d0c3_e511_7599, from: 0x22c, to: 0x230, every_host: true, words: &[0xBE82_0444] },
    Code { len: 47232, fnv: 0xca55_d0c3_e511_7599, from: 0x330, to: 0x334, every_host: true, words: &[0xBE82_0444] },
    Code { len: 47232, fnv: 0xca55_d0c3_e511_7599, from: 0x338, to: 0x33c, every_host: true, words: &[0xBE82_0444] },
    Code { len: 47232, fnv: 0xca55_d0c3_e511_7599, from: 0x388c, to: 0x3890, every_host: true, words: &[0xBE84_0444] },
    Code { len: 47232, fnv: 0xca55_d0c3_e511_7599, from: 0x3894, to: 0x3898, every_host: true, words: &[0xBE84_0444] },
    Code { len: 4416, fnv: 0x13f0_69f6_805e_466c, from: 0x7c, to: 0x80, every_host: true, words: &[0xBE82_040A] },
    Code { len: 4416, fnv: 0x13f0_69f6_805e_466c, from: 0x3fc, to: 0x400, every_host: true, words: &[0xBE82_040A] },
    Code { len: 4416, fnv: 0x13f0_69f6_805e_466c, from: 0x404, to: 0x408, every_host: true, words: &[0xBE82_040A] },
    Code { len: 4416, fnv: 0x13f0_69f6_805e_466c, from: 0x748, to: 0x74c, every_host: true, words: &[0xBE82_040A] },
    Code { len: 4416, fnv: 0x13f0_69f6_805e_466c, from: 0xeb0, to: 0xeb4, every_host: true, words: &[0xBE82_040A] },
    Code { len: 4416, fnv: 0x13f0_69f6_805e_466c, from: 0xeb8, to: 0xebc, every_host: true, words: &[0xBE82_040A] },
    Code { len: 8896, fnv: 0x6aed_f0ff_ae60_afac, from: 0x6c, to: 0x70, every_host: true, words: &[0xBE82_0406] },
    Code { len: 8896, fnv: 0x6aed_f0ff_ae60_afac, from: 0x170, to: 0x174, every_host: true, words: &[0xBE8E_0406] },
    Code { len: 8896, fnv: 0x6aed_f0ff_ae60_afac, from: 0x204, to: 0x208, every_host: true, words: &[0xBE82_0406] },
    Code { len: 8896, fnv: 0x6aed_f0ff_ae60_afac, from: 0x20c, to: 0x210, every_host: true, words: &[0xBE82_0406] },
    Code { len: 8896, fnv: 0x6aed_f0ff_ae60_afac, from: 0x4c4, to: 0x4c8, every_host: true, words: &[0xBE82_0406] },
    Code { len: 8896, fnv: 0x6aed_f0ff_ae60_afac, from: 0x4cc, to: 0x4d0, every_host: true, words: &[0xBE82_0406] },
    Code { len: 8896, fnv: 0x6aed_f0ff_ae60_afac, from: 0x818, to: 0x81c, every_host: true, words: &[0xBE82_0406] },
]
}
