`timescale 1ns / 1ps

// dot64.v — 64-weight binary dot product.
// 8 weight bytes (64 binary weights, packed 8 per byte) +
// 64 activation bytes (int8) → 1 int16 accumulator.
//
// Weight bit m of byte w[k] pairs with activation a[k*8 + m].
// Weight encoding: 0 → -1, 1 → +1.
// Activation encoding: int8 two's complement.
// Accumulator: int16, sign-extended, no saturation.

module dot64 (
    input  wire [7:0]  w0, w1, w2, w3, w4, w5, w6, w7,
    input  wire [7:0]  a0,  a1,  a2,  a3,  a4,  a5,  a6,  a7,
    input  wire [7:0]  a8,  a9,  a10, a11, a12, a13, a14, a15,
    input  wire [7:0]  a16, a17, a18, a19, a20, a21, a22, a23,
    input  wire [7:0]  a24, a25, a26, a27, a28, a29, a30, a31,
    input  wire [7:0]  a32, a33, a34, a35, a36, a37, a38, a39,
    input  wire [7:0]  a40, a41, a42, a43, a44, a45, a46, a47,
    input  wire [7:0]  a48, a49, a50, a51, a52, a53, a54, a55,
    input  wire [7:0]  a56, a57, a58, a59, a60, a61, a62, a63,
    output reg signed [15:0] result
);

    // Convert packed binary weight bit to signed value: 0 -> -1, 1 -> +1.
    function signed [7:0] wbit_signed;
        input [7:0] w;
        input [2:0] i;
        begin
            wbit_signed = (w >> i) & 1 ? 8'sd1 : -8'sd1;
        end
    endfunction

    // Convert unsigned activation byte to signed int8 (two's complement).
    function signed [7:0] abyte_signed;
        input [7:0] a;
        begin
            abyte_signed = (a >= 8'd128) ? (a - 8'd256) : a;
        end
    endfunction

    always @(*) begin
        result = 16'sd0;
        // Byte w0: bits 0-7 pair with activations a0..a7
        result = result + (wbit_signed(w0, 3'd0) * abyte_signed(a0));
        result = result + (wbit_signed(w0, 3'd1) * abyte_signed(a1));
        result = result + (wbit_signed(w0, 3'd2) * abyte_signed(a2));
        result = result + (wbit_signed(w0, 3'd3) * abyte_signed(a3));
        result = result + (wbit_signed(w0, 3'd4) * abyte_signed(a4));
        result = result + (wbit_signed(w0, 3'd5) * abyte_signed(a5));
        result = result + (wbit_signed(w0, 3'd6) * abyte_signed(a6));
        result = result + (wbit_signed(w0, 3'd7) * abyte_signed(a7));
        // Byte w1: bits 0-7 pair with activations a8..a15
        result = result + (wbit_signed(w1, 3'd0) * abyte_signed(a8));
        result = result + (wbit_signed(w1, 3'd1) * abyte_signed(a9));
        result = result + (wbit_signed(w1, 3'd2) * abyte_signed(a10));
        result = result + (wbit_signed(w1, 3'd3) * abyte_signed(a11));
        result = result + (wbit_signed(w1, 3'd4) * abyte_signed(a12));
        result = result + (wbit_signed(w1, 3'd5) * abyte_signed(a13));
        result = result + (wbit_signed(w1, 3'd6) * abyte_signed(a14));
        result = result + (wbit_signed(w1, 3'd7) * abyte_signed(a15));
        // Byte w2: bits 0-7 pair with activations a16..a23
        result = result + (wbit_signed(w2, 3'd0) * abyte_signed(a16));
        result = result + (wbit_signed(w2, 3'd1) * abyte_signed(a17));
        result = result + (wbit_signed(w2, 3'd2) * abyte_signed(a18));
        result = result + (wbit_signed(w2, 3'd3) * abyte_signed(a19));
        result = result + (wbit_signed(w2, 3'd4) * abyte_signed(a20));
        result = result + (wbit_signed(w2, 3'd5) * abyte_signed(a21));
        result = result + (wbit_signed(w2, 3'd6) * abyte_signed(a22));
        result = result + (wbit_signed(w2, 3'd7) * abyte_signed(a23));
        // Byte w3: bits 0-7 pair with activations a24..a31
        result = result + (wbit_signed(w3, 3'd0) * abyte_signed(a24));
        result = result + (wbit_signed(w3, 3'd1) * abyte_signed(a25));
        result = result + (wbit_signed(w3, 3'd2) * abyte_signed(a26));
        result = result + (wbit_signed(w3, 3'd3) * abyte_signed(a27));
        result = result + (wbit_signed(w3, 3'd4) * abyte_signed(a28));
        result = result + (wbit_signed(w3, 3'd5) * abyte_signed(a29));
        result = result + (wbit_signed(w3, 3'd6) * abyte_signed(a30));
        result = result + (wbit_signed(w3, 3'd7) * abyte_signed(a31));
        // Byte w4: bits 0-7 pair with activations a32..a39
        result = result + (wbit_signed(w4, 3'd0) * abyte_signed(a32));
        result = result + (wbit_signed(w4, 3'd1) * abyte_signed(a33));
        result = result + (wbit_signed(w4, 3'd2) * abyte_signed(a34));
        result = result + (wbit_signed(w4, 3'd3) * abyte_signed(a35));
        result = result + (wbit_signed(w4, 3'd4) * abyte_signed(a36));
        result = result + (wbit_signed(w4, 3'd5) * abyte_signed(a37));
        result = result + (wbit_signed(w4, 3'd6) * abyte_signed(a38));
        result = result + (wbit_signed(w4, 3'd7) * abyte_signed(a39));
        // Byte w5: bits 0-7 pair with activations a40..a47
        result = result + (wbit_signed(w5, 3'd0) * abyte_signed(a40));
        result = result + (wbit_signed(w5, 3'd1) * abyte_signed(a41));
        result = result + (wbit_signed(w5, 3'd2) * abyte_signed(a42));
        result = result + (wbit_signed(w5, 3'd3) * abyte_signed(a43));
        result = result + (wbit_signed(w5, 3'd4) * abyte_signed(a44));
        result = result + (wbit_signed(w5, 3'd5) * abyte_signed(a45));
        result = result + (wbit_signed(w5, 3'd6) * abyte_signed(a46));
        result = result + (wbit_signed(w5, 3'd7) * abyte_signed(a47));
        // Byte w6: bits 0-7 pair with activations a48..a55
        result = result + (wbit_signed(w6, 3'd0) * abyte_signed(a48));
        result = result + (wbit_signed(w6, 3'd1) * abyte_signed(a49));
        result = result + (wbit_signed(w6, 3'd2) * abyte_signed(a50));
        result = result + (wbit_signed(w6, 3'd3) * abyte_signed(a51));
        result = result + (wbit_signed(w6, 3'd4) * abyte_signed(a52));
        result = result + (wbit_signed(w6, 3'd5) * abyte_signed(a53));
        result = result + (wbit_signed(w6, 3'd6) * abyte_signed(a54));
        result = result + (wbit_signed(w6, 3'd7) * abyte_signed(a55));
        // Byte w7: bits 0-7 pair with activations a56..a63
        result = result + (wbit_signed(w7, 3'd0) * abyte_signed(a56));
        result = result + (wbit_signed(w7, 3'd1) * abyte_signed(a57));
        result = result + (wbit_signed(w7, 3'd2) * abyte_signed(a58));
        result = result + (wbit_signed(w7, 3'd3) * abyte_signed(a59));
        result = result + (wbit_signed(w7, 3'd4) * abyte_signed(a60));
        result = result + (wbit_signed(w7, 3'd5) * abyte_signed(a61));
        result = result + (wbit_signed(w7, 3'd6) * abyte_signed(a62));
        result = result + (wbit_signed(w7, 3'd7) * abyte_signed(a63));
    end

endmodule
