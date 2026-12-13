`timescale 1ns / 1ps

// b1_linear_32x64_tb.v — Testbench for B1 linear layer.
// Compares generated Verilog against Python golden model expectations.
//
// Test vectors (from b1/golden/b1_linear_reference.py --selftest):
//   test 1: all_pos_none   — all weights +1, all acts +1, bias 0, mode none   →  64
//   test 2: all_neg_w_none — all weights -1, all acts +1, bias 0, mode none   → -64
//   test 3: neg_acts_none  — all weights +1, all acts -1, bias 0, mode none   → -64
//   test 4: mixed_w_none   — alternating weights, all acts +1, bias 0, none   →   0
//   test 5: zero_acts      — all weights +1, all acts 0,   bias 0, mode none   →   0
//   test 6: bias_only      — all weights 0, all acts 0,   bias 10, mode none  →  10
//   test 7: single_pos     — act[0]=127, rest 0, all weights +1, bias 0       → 127
//   test 8: single_neg     — act[0]=-128, rest 0, all weights +1, bias 0      → -128
//   test 9: max_pos        — all weights +1, all acts 127, bias 0, mode none   → 8128
//   test 10: max_neg       — all weights +1, all acts -128, bias 0, mode none  → -8192
//   test 11: relu_zero_sum — alternating 5/-5, all weights +1, bias 0, relu   →   0
//   test 12: clamp8_sat    — all weights +1, all acts 127, bias 0, clamp8      → 127
//
// Interface: weights[2047:0] (256 bytes), activations[511:0] (64 bytes),
// biases[511:0] (32 int16 LE), mode[1:0], results[511:0] (32 int16).

module b1_linear_32x64_tb;

    reg clk;
    reg rst_n;
    reg en;

    reg [2047:0] weights;
    reg [511:0]  activations;
    reg [511:0]  biases;
    reg [1:0]    mode;
    wire [511:0] results;
    wire ready;

    integer tests_passed;
    integer tests_failed;
    integer test_num;
    integer i;

    // Instantiate the DUT
    B1Linear32x64 dut (
        .clk(clk),
        .rst_n(rst_n),
        .en(en),
        .weights(weights),
        .activations(activations),
        .biases(biases),
        .mode(mode),
        .results(results),
        .ready(ready)
    );

    // Clock generation: 10 ns period
    initial begin
        clk = 0;
        forever #5 clk = ~clk;
    end

    // Task: set all weight bytes to a value
    task set_all_weights;
        input [7:0] val;
        begin
            weights = {256{val}};
        end
    endtask

    // Task: set all activation bytes to a value
    task set_all_activations;
        input [7:0] val;
        begin
            activations = {64{val}};
        end
    endtask

    // Task: run a single linear layer test case, checking all 32 rows
    task run_linear_test;
        input [7:0] wval;
        input [7:0] aval;
        input [15:0] bval;
        input [1:0]  mval;
        input signed [15:0] exp;
        integer row_errors;
        begin
            test_num = test_num + 1;
            set_all_weights(wval);
            set_all_activations(aval);
            biases = {32{bval}};
            mode = mval;
            #1;
            row_errors = 0;
            for (i = 0; i < 32; i = i + 1) begin
                if (results[i*16 +: 16] !== exp) begin
                    row_errors = row_errors + 1;
                end
            end
            if (row_errors == 0) begin
                $display("PASS  test %0d: all 32 rows = %d", test_num, exp);
                tests_passed = tests_passed + 1;
            end else begin
                $display("FAIL  test %0d: %0d rows mismatched (expected %d)",
                         test_num, row_errors, exp);
                tests_failed = tests_failed + 1;
            end
        end
    endtask

    initial begin
        tests_passed = 0;
        tests_failed = 0;
        test_num = 0;

        // Reset
        rst_n = 0;
        en = 0;
        weights = 0;
        activations = 0;
        biases = 0;
        mode = 0;
        #20;
        rst_n = 1;
        en = 1;
        #10;

        $display("Starting B1 linear_32x64 bit-exact tests...");
        $display("");

        // Test 1: All weights +1 (0xFF), all activations +1, bias 0, mode none → 64
        run_linear_test(8'hFF, 8'h01, 16'd0, 2'd0, 16'd64);

        // Test 2: All weights -1 (0x00), all activations +1, bias 0, mode none → -64
        run_linear_test(8'h00, 8'h01, 16'd0, 2'd0, -16'sd64);

        // Test 3: All weights +1, all activations -1, bias 0, mode none → -64
        run_linear_test(8'hFF, 8'hFF, 16'd0, 2'd0, -16'sd64);

        // Test 4: Alternating weights (0xAA), all activations +1, bias 0, mode none → 0
        run_linear_test(8'hAA, 8'h01, 16'd0, 2'd0, 16'd0);

        // Test 5: Zero activations → all rows = 0
        run_linear_test(8'hFF, 8'h00, 16'd0, 2'd0, 16'd0);

        // Test 6: Bias only → all rows = 10
        run_linear_test(8'h00, 8'h00, 16'd10, 2'd0, 16'd10);

        // Test 7: Single activation col 0 = 127 → all rows = 127
        begin
            test_num = test_num + 1;
            set_all_weights(8'hFF);
            activations = 0;
            activations[7:0] = 8'd127;
            biases = {32{16'd0}};
            mode = 2'd0;
            #1;
            if (check_all_rows(16'd127)) begin
                $display("PASS  test %0d: single_pos: all 32 rows = 127", test_num);
                tests_passed = tests_passed + 1;
            end else begin
                $display("FAIL  test %0d: single_pos", test_num);
                tests_failed = tests_failed + 1;
            end
        end

        // Test 8: Single activation col 0 = -128 → all rows = -128
        begin
            test_num = test_num + 1;
            set_all_weights(8'hFF);
            activations = 0;
            activations[7:0] = 8'h80;
            biases = {32{16'd0}};
            mode = 2'd0;
            #1;
            if (check_all_rows(-16'sd128)) begin
                $display("PASS  test %0d: single_neg: all 32 rows = -128", test_num);
                tests_passed = tests_passed + 1;
            end else begin
                $display("FAIL  test %0d: single_neg", test_num);
                tests_failed = tests_failed + 1;
            end
        end

        // Test 9: Max positive: all acts 127 → all rows = 8128
        run_linear_test(8'hFF, 8'd127, 16'd0, 2'd0, 16'd8128);

        // Test 10: Max negative: all acts -128 → all rows = -8192
        run_linear_test(8'hFF, 8'h80, 16'd0, 2'd0, -16'sd8192);

        // Test 11: ReLU: alternating 5/-5 → all rows = 0
        begin
            test_num = test_num + 1;
            set_all_weights(8'hFF);
            for (i = 0; i < 64; i = i + 1) begin
                if (i % 2 == 0)
                    activations[i*8 +: 8] = 8'd5;
                else
                    activations[i*8 +: 8] = 8'hFB; // -5 as int8
            end
            biases = {32{16'd0}};
            mode = 2'd1; // relu
            #1;
            if (check_all_rows(16'd0)) begin
                $display("PASS  test %0d: relu_zero_sum: all 32 rows = 0", test_num);
                tests_passed = tests_passed + 1;
            end else begin
                $display("FAIL  test %0d: relu_zero_sum", test_num);
                tests_failed = tests_failed + 1;
            end
        end

        // Test 12: Clamp8: all acts 127 → clamp(8128) = 127
        run_linear_test(8'hFF, 8'd127, 16'd0, 2'd2, 16'd127);

        $display("");
        $display("Results: %0d passed, %0d failed", tests_passed, tests_failed);

        if (tests_failed == 0) begin
            $display("ALL TESTS PASSED");
        end else begin
            $display("SOME TESTS FAILED");
        end

        $finish;
    end

    // Helper: check all 32 rows against expected value
    function check_all_rows;
        input signed [15:0] expected;
        begin
            check_all_rows = 1;
            for (i = 0; i < 32; i = i + 1) begin
                if (results[i*16 +: 16] !== expected) begin
                    check_all_rows = 0;
                end
            end
        end
    endfunction

endmodule
