`timescale 1ns / 1ps

// b1_linear_32x64.v — B1 linear layer: y = activation(W * x + b).
// 32 rows x 64 columns binary weights × 64 int8 activations + 32 int16 biases
// → 32 int16 outputs.
// Hand-written Verilog implementing the interface documented in
// b1/specs/b1_linear_32x64.t27.
//
// NOTE: The .t27 compiler currently lowers individual scalar parameters, not
// arrays or loops. This RTL implements the same function; direct .t27 lowering
// requires array/loop construct support (future work).
//
// Interface:
//   input  wire [2047:0] weights   — 256 weight bytes
//   input  wire [511:0]  activations — 64 activation bytes (int8)
//   input  wire [511:0]  biases    — 32 little-endian int16 values
//   input  wire [1:0]    mode      — 0=none, 1=relu, 2=clamp8
//   input  wire          clk, rst_n, en
//   output wire [511:0]  results   — 32 int16: results[15:0] = row 0
//   output wire          ready

module B1Linear32x64 (
    input  wire        clk,
    input  wire        rst_n,
    input  wire        en,
    input  wire [2047:0] weights,   // 256 bytes: weights[7:0] = byte 0
    input  wire [511:0]   activations, // 64 bytes: activations[7:0] = byte 0
    input  wire [511:0]   biases,     // 32 int16 LE: biases[15:0] = bias 0
    input  wire [1:0]     mode,       // 0=none, 1=relu, 2=clamp8
    output wire [511:0]   results,    // 32 int16: results[15:0] = row 0
    output wire           ready
);

    // Bias decoding: bias[i] = biases[i*2 + 1] << 8 | biases[i*2], sign-extended
    wire signed [15:0] bias [0:31];
    genvar b;
    generate
        for (b = 0; b < 32; b = b + 1) begin : gen_bias
            // Bias b is at bits [b*16 + 15 : b*16], little-endian: low byte first
            wire [7:0] bias_lo = biases[b*16 +: 8];
            wire [7:0] bias_hi = biases[b*16 + 8 +: 8];
            assign bias[b] = {bias_hi, bias_lo}; // 16-bit signed: hi byte MSB is sign
        end
    endgenerate

    // Row computation: 32 dot64 instances + bias + activation
    genvar i;
    generate
        for (i = 0; i < 32; i = i + 1) begin : gen_linear_row
            // Row i uses weight bytes [i*8 : i*8+7], each at bit position (byte_idx)*8
            wire [7:0] rw0 = weights[(i*64 + 0) +: 8];
            wire [7:0] rw1 = weights[(i*64 + 8) +: 8];
            wire [7:0] rw2 = weights[(i*64 + 16) +: 8];
            wire [7:0] rw3 = weights[(i*64 + 24) +: 8];
            wire [7:0] rw4 = weights[(i*64 + 32) +: 8];
            wire [7:0] rw5 = weights[(i*64 + 40) +: 8];
            wire [7:0] rw6 = weights[(i*64 + 48) +: 8];
            wire [7:0] rw7 = weights[(i*64 + 56) +: 8];

            wire signed [15:0] dot_result;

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
                .result(dot_result)
            );

            // Bias + activation
            wire signed [15:0] biased = dot_result + bias[i];
            wire signed [15:0] activated;

            assign activated = (mode == 2'd1) ? (biased > 16'sd0 ? biased : 16'sd0) :
                               (mode == 2'd2) ? (biased > 16'sd127 ? 16'sd127 :
                                                (biased < -16'sd128 ? -16'sd128 : biased)) :
                               biased;

            assign results[i*16 +: 16] = activated;
        end
    endgenerate

    assign ready = en & rst_n;

endmodule
