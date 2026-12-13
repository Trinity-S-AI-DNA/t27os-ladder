`timescale 1ns / 1ps

// b1_dot_product_256_tb.v — Testbench for B1 dot-product kernel.
// Compares generated Verilog against Python golden model expectations.
//
// Test vectors (from b1/specs/b1_dot_product_256.t27):
//   dot8(0xFF, 1,1,1,1,1,1,1,1)  =  +8  (all weights +1, all acts +1)
//   dot8(0x00, 1,1,1,1,1,1,1,1)  =  -8  (all weights -1, all acts +1)
//   dot8(0xAA, 1,1,1,1,1,1,1,1)  =   0  (alternating weights, all acts +1)
//   dot8(0xFF, 255,255,255,255,255,255,255,255) = -8  (all weights +1, all acts -1)
//
// Note: The generated RTL's on_comb() calls dot8(w0, a0..a7) + dot8(w1..w31, 0,..,0).
// Since w1..w31 are paired with zero activations, only dot8(w0, a0..a7) contributes.

module b1_dot_product_256_tb;

    // Clock
    reg clk;
    reg rst_n;
    reg en;

    // Weight inputs (32 bytes, 256 binary weights packed 8 per byte)
    reg [7:0] w0, w1, w2, w3, w4, w5, w6, w7;
    reg [7:0] w8, w9, w10, w11, w12, w13, w14, w15;
    reg [7:0] w16, w17, w18, w19, w20, w21, w22, w23;
    reg [7:0] w24, w25, w26, w27, w28, w29, w30, w31;

    // Activation inputs (8 bytes in minimal demonstrator)
    reg [7:0] a0, a1, a2, a3, a4, a5, a6, a7;

    // Output
    wire signed [15:0] result;

    // Test counters
    integer tests_passed;
    integer tests_failed;
    integer test_num;

    // Instantiate the DUT
    B1DotProduct256 dut (
        .clk(clk),
        .rst_n(rst_n),
        .en(en),
        .w0(w0), .w1(w1), .w2(w2), .w3(w3), .w4(w4), .w5(w5), .w6(w6), .w7(w7),
        .w8(w8), .w9(w9), .w10(w10), .w11(w11), .w12(w12), .w13(w13), .w14(w14), .w15(w15),
        .w16(w16), .w17(w17), .w18(w18), .w19(w19), .w20(w20), .w21(w21), .w22(w22), .w23(w23),
        .w24(w24), .w25(w25), .w26(w26), .w27(w27), .w28(w28), .w29(w29), .w30(w30), .w31(w31),
        .a0(a0), .a1(a1), .a2(a2), .a3(a3), .a4(a4), .a5(a5), .a6(a6), .a7(a7),
        .result(result)
    );

    // Clock generation: 10 ns period
    initial begin
        clk = 0;
        forever #5 clk = ~clk;
    end

    initial begin
        tests_passed = 0;
        tests_failed = 0;
        test_num = 0;

        // Reset
        rst_n = 0;
        en = 0;
        w0 = 0; w1 = 0; w2 = 0; w3 = 0; w4 = 0; w5 = 0; w6 = 0; w7 = 0;
        w8 = 0; w9 = 0; w10 = 0; w11 = 0; w12 = 0; w13 = 0; w14 = 0; w15 = 0;
        w16 = 0; w17 = 0; w18 = 0; w19 = 0; w20 = 0; w21 = 0; w22 = 0; w23 = 0;
        w24 = 0; w25 = 0; w26 = 0; w27 = 0; w29 = 0; w30 = 0; w31 = 0;
        a0 = 0; a1 = 0; a2 = 0; a3 = 0; a4 = 0; a5 = 0; a6 = 0; a7 = 0;
        #20;
        rst_n = 1;
        #10;

        $display("Starting B1 dot_product_256 bit-exact tests...");
        $display("");

        // ---- Test 1: All weights +1 (0xFF), all activations +1 → 8 ----
        test_num = test_num + 1;
        w0 = 8'hFF; w1 = 8'h00; w2 = 8'h00; w3 = 8'h00; w4 = 8'h00; w5 = 8'h00; w6 = 8'h00; w7 = 8'h00;
        w8 = 8'h00; w9 = 8'h00; w10 = 8'h00; w11 = 8'h00; w12 = 8'h00; w13 = 8'h00; w14 = 8'h00; w15 = 8'h00;
        w16 = 8'h00; w17 = 8'h00; w18 = 8'h00; w19 = 8'h00; w20 = 8'h00; w21 = 8'h00; w22 = 8'h00; w23 = 8'h00;
        w24 = 8'h00; w25 = 8'h00; w26 = 8'h00; w27 = 8'h00; w28 = 8'h00; w29 = 8'h00; w30 = 8'h00; w31 = 8'h00;
        a0 = 8'h01; a1 = 8'h01; a2 = 8'h01; a3 = 8'h01; a4 = 8'h01; a5 = 8'h01; a6 = 8'h01; a7 = 8'h01;
        en = 1;
        #1;
        if (result === 8) begin
            $display("PASS  test %0d (all_pos): result = %d (expected 8)", test_num, result);
            tests_passed = tests_passed + 1;
        end else begin
            $display("FAIL  test %0d (all_pos): result = %d (expected 8)", test_num, result);
            tests_failed = tests_failed + 1;
        end

        // ---- Test 2: All weights -1 (0x00), all activations +1 → -8 ----
        test_num = test_num + 1;
        w0 = 8'h00;
        a0 = 8'h01; a1 = 8'h01; a2 = 8'h01; a3 = 8'h01; a4 = 8'h01; a5 = 8'h01; a6 = 8'h01; a7 = 8'h01;
        en = 1;
        #1;
        if (result === -8) begin
            $display("PASS  test %0d (all_neg): result = %d (expected -8)", test_num, result);
            tests_passed = tests_passed + 1;
        end else begin
            $display("FAIL  test %0d (all_neg): result = %d (expected -8)", test_num, result);
            tests_failed = tests_failed + 1;
        end

        // ---- Test 3: Alternating weights (0xAA), all activations +1 → 0 ----
        test_num = test_num + 1;
        w0 = 8'hAA;
        a0 = 8'h01; a1 = 8'h01; a2 = 8'h01; a3 = 8'h01; a4 = 8'h01; a5 = 8'h01; a6 = 8'h01; a7 = 8'h01;
        en = 1;
        #1;
        if (result === 0) begin
            $display("PASS  test %0d (mixed): result = %d (expected 0)", test_num, result);
            tests_passed = tests_passed + 1;
        end else begin
            $display("FAIL  test %0d (mixed): result = %d (expected 0)", test_num, result);
            tests_failed = tests_failed + 1;
        end

        // ---- Test 4: All weights +1 (0xFF), all activations -1 (0xFF as u8 = -1 as i8) → -8 ----
        test_num = test_num + 1;
        w0 = 8'hFF;
        a0 = 8'hFF; a1 = 8'hFF; a2 = 8'hFF; a3 = 8'hFF; a4 = 8'hFF; a5 = 8'hFF; a6 = 8'hFF; a7 = 8'hFF;
        en = 1;
        #1;
        if (result === -8) begin
            $display("PASS  test %0d (neg_acts): result = %d (expected -8)", test_num, result);
            tests_passed = tests_passed + 1;
        end else begin
            $display("FAIL  test %0d (neg_acts): result = %d (expected -8)", test_num, result);
            tests_failed = tests_failed + 1;
        end

        $display("");
        $display("Results: %0d passed, %0d failed", tests_passed, tests_failed);

        if (tests_failed == 0) begin
            $display("ALL TESTS PASSED");
        end else begin
            $display("SOME TESTS FAILED");
        end

        $finish;
    end

endmodule
