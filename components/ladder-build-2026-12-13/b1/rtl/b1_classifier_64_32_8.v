`timescale 1ns / 1ps

// b1_classifier_64_32_8.v — B1 tiny classifier: 64 -> 32 -> 8.
//
// Layer 1: 64 int8 features x 32x64 B1 weights + int16 bias + ReLU -> 32 int16
// Layer 2: 32 int16 features (clamped to int8) x 8x32 B1 weights + int16 bias -> 8 int16
//
// Hand-written Verilog implementing the interface documented in
// b1/specs/b1_classifier_64_32_8.t27 (to be created).
//
// Interface:
//   input  wire [2047:0] weights1   — 256 weight bytes, layer 1
//   input  wire [511:0]  activations — 64 activation bytes (int8)
//   input  wire [511:0]  biases1    — 32 little-endian int16, layer 1
//   input  wire [255:0]  weights2   — 32 weight bytes, layer 2
//   input  wire [127:0]  biases2    — 8 little-endian int16, layer 2
//   input  wire          clk, rst_n, en
//   output wire [127:0]  results    — 8 int16: results[15:0] = class 0
//   output wire          ready

module B1Classifier64x32x8 (
    input  wire        clk,
    input  wire        rst_n,
    input  wire        en,
    input  wire [2047:0] weights1,   // 256 bytes layer 1
    input  wire [511:0]   activations, // 64 bytes int8 input
    input  wire [511:0]   biases1,     // 32 int16 LE layer 1
    input  wire [255:0]   weights2,    // 32 bytes layer 2
    input  wire [127:0]   biases2,     // 8 int16 LE layer 2
    output wire [127:0]   results,     // 8 int16 class scores
    output wire           ready
);

    // -------------------------------------------------------
    // Layer 1: B1Linear32x64 (64 -> 32, ReLU activation mode=1)
    // -------------------------------------------------------
    wire signed [511:0] layer1_raw;   // 32 int16

    B1Linear32x64 layer1 (
        .clk(clk),
        .rst_n(rst_n),
        .en(en),
        .weights(weights1),
        .activations(activations),
        .biases(biases1),
        .mode(2'd1),   // ReLU
        .results(layer1_raw),
        .ready()
    );

    // -------------------------------------------------------
    // Clamp layer 1 output to int8 range [-128, 127]
    // -------------------------------------------------------
    wire signed [7:0] layer1_int8 [0:31];
    genvar c;
    generate
        for (c = 0; c < 32; c = c + 1) begin : gen_clamp
            wire signed [15:0] v = layer1_raw[c*16 +: 16];
            assign layer1_int8[c] = (v > 16'sd127) ? 8'sd127 :
                                    (v < -16'sd128) ? -8'sd128 : v[7:0];
        end
    endgenerate

    // -------------------------------------------------------
    // Layer 2: 8 x dot32 (32 -> 8)
    // Each dot32 instance uses 4 weight bytes from weights2
    // and all 32 clamped activations.
    // -------------------------------------------------------
    genvar r;
    generate
        for (r = 0; r < 8; r = r + 1) begin : gen_class
            wire [7:0] cw0 = weights2[(r*4 + 0) +: 8];
            wire [7:0] cw1 = weights2[(r*4 + 1) +: 8];
            wire [7:0] cw2 = weights2[(r*4 + 2) +: 8];
            wire [7:0] cw3 = weights2[(r*4 + 3) +: 8];

            wire signed [15:0] class_result;

            dot32 class_dot32 (
                .w0(cw0), .w1(cw1), .w2(cw2), .w3(cw3),
                .a0(layer1_int8[0]),  .a1(layer1_int8[1]),
                .a2(layer1_int8[2]),  .a3(layer1_int8[3]),
                .a4(layer1_int8[4]),  .a5(layer1_int8[5]),
                .a6(layer1_int8[6]),  .a7(layer1_int8[7]),
                .a8(layer1_int8[8]),  .a9(layer1_int8[9]),
                .a10(layer1_int8[10]), .a11(layer1_int8[11]),
                .a12(layer1_int8[12]), .a13(layer1_int8[13]),
                .a14(layer1_int8[14]), .a15(layer1_int8[15]),
                .a16(layer1_int8[16]), .a17(layer1_int8[17]),
                .a18(layer1_int8[18]), .a19(layer1_int8[19]),
                .a20(layer1_int8[20]), .a21(layer1_int8[21]),
                .a22(layer1_int8[22]), .a23(layer1_int8[23]),
                .a24(layer1_int8[24]), .a25(layer1_int8[25]),
                .a26(layer1_int8[26]), .a27(layer1_int8[27]),
                .a28(layer1_int8[28]), .a29(layer1_int8[29]),
                .a30(layer1_int8[30]), .a31(layer1_int8[31]),
                .result(class_result)
            );

            // Add layer 2 bias
            // Bias r is at bits [r*16 + 15 : r*16], little-endian: low byte first
            wire [7:0] bias_lo = biases2[r*16 +: 8];
            wire [7:0] bias_hi = biases2[r*16 + 8 +: 8];
            wire signed [15:0] bias_val = {bias_hi, bias_lo};

            assign results[r*16 +: 16] = class_result + bias_val;
        end
    endgenerate

    assign ready = en & rst_n;

endmodule
