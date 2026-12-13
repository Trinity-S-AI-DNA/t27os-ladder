`timescale 1ns / 1ps

// b1_matvec_256x64.v — Binary-weight matrix-vector kernel.
// 256 x 64 binary weights × 64 int8 activations → 256 int16 accumulators.
// Hand-written Verilog implementing the interface documented in
// b1/specs/b1_matvec_256x64.t27.
//
// NOTE: The .t27 compiler currently lowers individual scalar parameters, not
// arrays or loops. A full 2048-weight-byte + 64-activation-byte parameter list
// exceeds practical lowering limits. This RTL implements the same function;
// direct .t27 lowering requires array/loop construct support (future work).
//
// Interface:
//   input  [16383:0] weights  — 2048 weight bytes, row-major
//   input  [511:0]   activations — 64 activation bytes (int8)
//   output [4095:0]  results  — 256 int16 accumulators
//   input  wire      clk, rst_n, en
//   output wire      ready

module B1MatVec256x64 (
    input  wire        clk,
    input  wire        rst_n,
    input  wire        en,
    input  wire [16383:0] weights,   // 2048 bytes: weights[7:0] = byte 0
    input  wire [511:0]   activations, // 64 bytes: activations[7:0] = byte 0
    output wire signed [4095:0]  results,   // 256 int16: results[15:0] = row 0
    output wire           ready
);

    // Byte extraction: weights is [16383:0], byte k = weights[k*8 +: 8]
    // activations is [511:0], byte k = activations[k*8 +: 8]

    genvar i;
    generate
        for (i = 0; i < 256; i = i + 1) begin : gen_matvec_row
            // Row i uses weight bytes [i*8 : i*8+7]
            wire [7:0] rw0 = weights[(i*64 + 0*8) +: 8];
            wire [7:0] rw1 = weights[(i*64 + 1*8) +: 8];
            wire [7:0] rw2 = weights[(i*64 + 2*8) +: 8];
            wire [7:0] rw3 = weights[(i*64 + 3*8) +: 8];
            wire [7:0] rw4 = weights[(i*64 + 4*8) +: 8];
            wire [7:0] rw5 = weights[(i*64 + 5*8) +: 8];
            wire [7:0] rw6 = weights[(i*64 + 6*8) +: 8];
            wire [7:0] rw7 = weights[(i*64 + 7*8) +: 8];

            dot64 row_dot64 (
                .w0(rw0), .w1(rw1), .w2(rw2), .w3(rw3),
                .w4(rw4), .w5(rw5), .w6(rw6), .w7(rw7),
                .a0(activations[0 +: 8]),  .a1(activations[8 +: 8]),
                .a2(activations[16 +: 8]), .a3(activations[24 +: 8]),
                .a4(activations[32 +: 8]), .a5(activations[40 +: 8]),
                .a6(activations[48 +: 8]), .a7(activations[56 +: 8]),
                .a8(activations[64 +: 8]),  .a9(activations[72 +: 8]),
                .a10(activations[80 +: 8]), .a11(activations[88 +: 8]),
                .a12(activations[96 +: 8]), .a13(activations[104 +: 8]),
                .a14(activations[112 +: 8]), .a15(activations[120 +: 8]),
                .a16(activations[128 +: 8]), .a17(activations[136 +: 8]),
                .a18(activations[144 +: 8]), .a19(activations[152 +: 8]),
                .a20(activations[160 +: 8]), .a21(activations[168 +: 8]),
                .a22(activations[176 +: 8]), .a23(activations[184 +: 8]),
                .a24(activations[192 +: 8]), .a25(activations[200 +: 8]),
                .a26(activations[208 +: 8]), .a27(activations[216 +: 8]),
                .a28(activations[224 +: 8]), .a29(activations[232 +: 8]),
                .a30(activations[240 +: 8]), .a31(activations[248 +: 8]),
                .a32(activations[256 +: 8]), .a33(activations[264 +: 8]),
                .a34(activations[272 +: 8]), .a35(activations[280 +: 8]),
                .a36(activations[288 +: 8]), .a37(activations[296 +: 8]),
                .a38(activations[304 +: 8]), .a39(activations[312 +: 8]),
                .a40(activations[320 +: 8]), .a41(activations[328 +: 8]),
                .a42(activations[336 +: 8]), .a43(activations[344 +: 8]),
                .a44(activations[352 +: 8]), .a45(activations[360 +: 8]),
                .a46(activations[368 +: 8]), .a47(activations[376 +: 8]),
                .a48(activations[384 +: 8]), .a49(activations[392 +: 8]),
                .a50(activations[400 +: 8]), .a51(activations[408 +: 8]),
                .a52(activations[416 +: 8]), .a53(activations[424 +: 8]),
                .a54(activations[432 +: 8]), .a55(activations[440 +: 8]),
                .a56(activations[448 +: 8]), .a57(activations[456 +: 8]),
                .a58(activations[464 +: 8]), .a59(activations[472 +: 8]),
                .a60(activations[480 +: 8]), .a61(activations[488 +: 8]),
                .a62(activations[496 +: 8]), .a63(activations[504 +: 8]),
                .result(results[i*16 +: 16])
            );
        end
    endgenerate

    assign ready = en & rst_n;

endmodule
