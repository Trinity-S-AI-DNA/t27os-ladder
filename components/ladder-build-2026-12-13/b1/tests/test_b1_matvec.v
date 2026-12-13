`timescale 1ns / 1ps

// b1_matvec_256x64_tb.v — Testbench for B1 matrix-vector kernel.
// Compares generated Verilog against Python golden model expectations.
//
// Test vectors (from b1/golden/b1_matvec_reference.py --selftest):
//   all_pos:     all weights +1 (0xFF), all activations +1  →  each row =  64
//   all_neg_w:   all weights -1 (0x00), all activations +1  →  each row = -64
//   neg_acts:    all weights +1 (0xFF), all activations -1  →  each row = -64
//   mixed_w:     alternating weights (0xAA), all acts +1    →  each row =   0
//   zero_acts:   all weights +1, all activations 0          →  each row =   0
//   single_pos:  act[0]=127, rest 0, all weights +1         →  each row = 127
//   single_neg:  act[0]=-128, rest 0, all weights +1        →  each row = -128
//   max_pos:     all weights +1, all activations 127        →  each row = 32512
//   max_neg:     all weights +1, all activations -128       →  each row = -32768
//
// Interface: weights[16383:0] (2048 bytes), activations[511:0] (64 bytes),
// results[4095:0] (256 int16).

module b1_matvec_256x64_tb;

    reg clk;
    reg rst_n;
    reg en;

    reg [16383:0] weights;
    reg [511:0]   activations;
    wire [4095:0] results;
    wire ready;

    integer tests_passed;
    integer tests_failed;
    integer test_num;
    integer i;

    // Instantiate the DUT
    B1MatVec256x64 dut (
        .clk(clk),
        .rst_n(rst_n),
        .en(en),
        .weights(weights),
        .activations(activations),
        .results(results),
        .ready(ready)
    );

    // Clock generation: 10 ns period
    initial begin
        clk = 0;
        forever #5 clk = ~clk;
    end

    // Helper: check all 256 rows against expected value
    // Returns 1 if all match, 0 otherwise
    function check_all_rows;
        input [15:0] expected;
        begin
            check_all_rows = 1;
            for (i = 0; i < 256; i = i + 1) begin
                if (results[i*16 +: 16] !== expected) begin
                    check_all_rows = 0;
                end
            end
        end
    endfunction

    initial begin
        tests_passed = 0;
        tests_failed = 0;
        test_num = 0;

        // Reset
        rst_n = 0;
        en = 0;
        weights = 0;
        activations = 0;
        #20;
        rst_n = 1;
        en = 1;
        #10;

        $display("Starting B1 matvec_256x64 bit-exact tests...");
        $display("");

        // ---- Test 1: All weights +1 (0xFF), all activations +1 → 64 ----
        test_num = test_num + 1;
        weights = {16384{1'b1}};   // all bytes 0xFF → all weights +1
        activations = {64{8'h01}}; // all bytes 0x01 → all activations +1
        #1;
        if (check_all_rows(16'd64)) begin
            $display("PASS  test %0d (all_pos): all 256 rows = 64", test_num);
            tests_passed = tests_passed + 1;
        end else begin
            $display("FAIL  test %0d (all_pos)", test_num);
            tests_failed = tests_failed + 1;
        end

        // ---- Test 2: All weights -1 (0x00), all activations +1 → -64 ----
        test_num = test_num + 1;
        weights = 0;               // all bytes 0x00 → all weights -1
        activations = {64{8'h01}}; // all bytes 0x01
        #1;
        if (check_all_rows(-16'sd64)) begin
            $display("PASS  test %0d (all_neg_weights): all 256 rows = -64", test_num);
            tests_passed = tests_passed + 1;
        end else begin
            $display("FAIL  test %0d (all_neg_weights)", test_num);
            tests_failed = tests_failed + 1;
        end

        // ---- Test 3: All weights +1, all activations -1 (0xFF as int8) → -64 ----
        test_num = test_num + 1;
        weights = {16384{1'b1}};   // all bytes 0xFF → all weights +1
        activations = {512{1'b1}}; // all bytes 0xFF → all activations -1 (int8)
        #1;
        if (check_all_rows(-16'sd64)) begin
            $display("PASS  test %0d (neg_acts): all 256 rows = -64", test_num);
            tests_passed = tests_passed + 1;
        end else begin
            $display("FAIL  test %0d (neg_acts)", test_num);
            tests_failed = tests_failed + 1;
        end

        // ---- Test 4: Alternating weights (0xAA), all activations +1 → 0 ----
        test_num = test_num + 1;
        weights = {16384{1'b0}}; // placeholder, set below
        // Build alternating pattern: each byte = 0xAA = 10101010
        for (i = 0; i < 2048; i = i + 1) begin
            weights[i*8 +: 8] = 8'hAA;
        end
        activations = {64{8'h01}}; // all bytes 0x01
        #1;
        if (check_all_rows(16'd0)) begin
            $display("PASS  test %0d (mixed_weights): all 256 rows = 0", test_num);
            tests_passed = tests_passed + 1;
        end else begin
            $display("FAIL  test %0d (mixed_weights)", test_num);
            tests_failed = tests_failed + 1;
        end

        // ---- Test 5: Zero activations → all rows = 0 ----
        test_num = test_num + 1;
        weights = {16384{1'b1}};   // all weights +1
        activations = 0;           // all activations 0
        #1;
        if (check_all_rows(16'd0)) begin
            $display("PASS  test %0d (zero_acts): all 256 rows = 0", test_num);
            tests_passed = tests_passed + 1;
        end else begin
            $display("FAIL  test %0d (zero_acts)", test_num);
            tests_failed = tests_failed + 1;
        end

        // ---- Test 6: Single activation at col 0 = 127, rest 0 → 127 ----
        test_num = test_num + 1;
        weights = {16384{1'b1}};   // all weights +1
        activations = 0;
        activations[7:0] = 8'd127; // column 0 = 127
        #1;
        if (check_all_rows(16'd127)) begin
            $display("PASS  test %0d (single_pos): all 256 rows = 127", test_num);
            tests_passed = tests_passed + 1;
        end else begin
            $display("FAIL  test %0d (single_pos)", test_num);
            tests_failed = tests_failed + 1;
        end

        // ---- Test 7: Single activation at col 0 = -128 (0x80) → -128 ----
        test_num = test_num + 1;
        weights = {16384{1'b1}};   // all weights +1
        activations = 0;
        activations[7:0] = 8'h80;  // column 0 = -128
        #1;
        if (check_all_rows(-16'sd128)) begin
            $display("PASS  test %0d (single_neg): all 256 rows = -128", test_num);
            tests_passed = tests_passed + 1;
        end else begin
            $display("FAIL  test %0d (single_neg)", test_num);
            tests_failed = tests_failed + 1;
        end

        // ---- Test 8: Max positive: all weights +1, all activations 127 → 8128 ----
        test_num = test_num + 1;
        weights = {16384{1'b1}};   // all weights +1
        for (i = 0; i < 64; i = i + 1) begin
            activations[i*8 +: 8] = 8'd127;
        end
        #1;
        if (check_all_rows(16'd8128)) begin
            $display("PASS  test %0d (max_pos): all 256 rows = 8128", test_num);
            tests_passed = tests_passed + 1;
        end else begin
            $display("FAIL  test %0d (max_pos)", test_num);
            tests_failed = tests_failed + 1;
        end

        // ---- Test 9: Max negative: all weights +1, all activations -128 → -8192 ----
        test_num = test_num + 1;
        weights = {16384{1'b1}};   // all weights +1
        for (i = 0; i < 64; i = i + 1) begin
            activations[i*8 +: 8] = 8'h80;
        end
        #1;
        if (check_all_rows(-16'sd8192)) begin
            $display("PASS  test %0d (max_neg): all 256 rows = -8192", test_num);
            tests_passed = tests_passed + 1;
        end else begin
            $display("FAIL  test %0d (max_neg)", test_num);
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
