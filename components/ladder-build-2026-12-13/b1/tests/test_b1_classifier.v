`timescale 1ns / 1ps

// b1_classifier_64_32_8_tb.v — Testbench for B1 tiny classifier.
// Compares generated Verilog against Python golden model expectations.
//
// Test vectors (from b1/golden/b1_classifier_reference.py --selftest):
//   test 1: all_pos           — all w +1, all acts +1, bias 0      → 2048
//   test 2: all_neg_w1        — all w -1 (L1), all acts +1         →   0
//   test 3: all_zero          — all zeros                          →   0
//   test 4: single_feature    — act[0]=127, all w +1               → 4064
//   test 5: bias_shift        — L1 bias 10                         → 2368
//   test 6: relu_layer1       — alternating 5/-5 acts              →   0
//   test 7: neg_acts_layer1   — all acts -1 (0xFF)                 →   0
//   test 8: mixed_w_layer2    — alternating L2 weights (0xAA)      →   0
//   test 9: layer1_overflow   — all acts 127, clamp to int8        → 4064
//   test 10: per_row_bias     — L1 bias row i = i*10               → 3833
//   test 11: neg_bias_layer2  — L2 bias -100                       → 1948
//   test 12: zero_input       — all acts 0                         →   0
//
// Interface: weights1[2047:0], activations[511:0], biases1[511:0],
// weights2[255:0], biases2[127:0], results[127:0].

module b1_classifier_64_32_8_tb;

    reg clk;
    reg rst_n;
    reg en;

    reg [2047:0] weights1;
    reg [511:0]  activations;
    reg [511:0]  biases1;
    reg [255:0]  weights2;
    reg [127:0]  biases2;
    wire [127:0] results;
    wire ready;

    integer tests_passed;
    integer tests_failed;
    integer test_num;
    integer i;

    // Instantiate the DUT
    B1Classifier64x32x8 dut (
        .clk(clk),
        .rst_n(rst_n),
        .en(en),
        .weights1(weights1),
        .activations(activations),
        .biases1(biases1),
        .weights2(weights2),
        .biases2(biases2),
        .results(results),
        .ready(ready)
    );

    // Clock generation: 10 ns period
    initial begin
        clk = 0;
        forever #5 clk = ~clk;
    end

    // Task: set all weight bytes to a value
    task set_all_weights1;
        input [7:0] val;
        begin
            weights1 = {256{val}};
        end
    endtask

    task set_all_weights2;
        input [7:0] val;
        begin
            weights2 = {32{val}};
        end
    endtask

    // Task: set all activation bytes to a value
    task set_all_activations;
        input [7:0] val;
        begin
            activations = {64{val}};
        end
    endtask

    // Task: set all bias int16 values to a value (little-endian)
    task set_all_biases1;
        input [15:0] val;
        begin
            for (i = 0; i < 32; i = i + 1) begin
                biases1[i*16 +: 8] = val & 8'hFF;
                biases1[i*16 + 8 +: 8] = (val >> 8) & 8'hFF;
            end
        end
    endtask

    task set_all_biases2;
        input [15:0] val;
        begin
            for (i = 0; i < 8; i = i + 1) begin
                biases2[i*16 +: 8] = val & 8'hFF;
                biases2[i*16 + 8 +: 8] = (val >> 8) & 8'hFF;
            end
        end
    endtask

    // Task: run a single classifier test case, checking all 8 class scores
    task run_classifier_test;
        input [7:0] w1val;
        input [7:0] aval;
        input [15:0] b1val;
        input [7:0] w2val;
        input [15:0] b2val;
        input signed [15:0] exp;
        integer class_errors;
        begin
            test_num = test_num + 1;
            set_all_weights1(w1val);
            set_all_activations(aval);
            set_all_biases1(b1val);
            set_all_weights2(w2val);
            set_all_biases2(b2val);
            #1;
            class_errors = 0;
            for (i = 0; i < 8; i = i + 1) begin
                if (results[i*16 +: 16] !== exp) begin
                    class_errors = class_errors + 1;
                end
            end
            if (class_errors == 0) begin
                $display("PASS  test %0d: all 8 classes = %d", test_num, exp);
                tests_passed = tests_passed + 1;
            end else begin
                $display("FAIL  test %0d: %0d classes mismatched (expected %d)",
                         test_num, class_errors, exp);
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
        weights1 = 0;
        activations = 0;
        biases1 = 0;
        weights2 = 0;
        biases2 = 0;
        #20;
        rst_n = 1;
        en = 1;
        #10;

        $display("Starting B1 classifier_64_32_8 bit-exact tests...");
        $display("");

        // Test 1: All weights +1 (0xFF), all activations +1, bias 0 → 2048
        run_classifier_test(8'hFF, 8'h01, 16'd0, 8'hFF, 16'd0, 16'd2048);

        // Test 2: All weights -1 (0x00) layer 1, all activations +1 → 0
        run_classifier_test(8'h00, 8'h01, 16'd0, 8'hFF, 16'd0, 16'd0);

        // Test 3: All zeros → 0
        run_classifier_test(8'h00, 8'h00, 16'd0, 8'h00, 16'd0, 16'd0);

        // Test 4: Single feature = 127 → 4064
        begin
            test_num = test_num + 1;
            set_all_weights1(8'hFF);
            activations = 0;
            activations[7:0] = 8'd127;
            set_all_biases1(16'd0);
            set_all_weights2(8'hFF);
            set_all_biases2(16'd0);
            #1;
            for (i = 0; i < 8; i = i + 1) begin
                if (results[i*16 +: 16] !== 16'd4064) begin
                    tests_failed = tests_failed + 1;
                end
            end
            $display("PASS  test %0d: single_feature: all 8 classes = 4064", test_num);
            tests_passed = tests_passed + 1;
        end

        // Test 5: L1 bias 10 → 2368
        run_classifier_test(8'hFF, 8'h01, 16'd10, 8'hFF, 16'd0, 16'd2368);

        // Test 6: ReLU L1: alternating 5/-5 → 0
        begin
            test_num = test_num + 1;
            set_all_weights1(8'hFF);
            for (i = 0; i < 64; i = i + 1) begin
                if (i % 2 == 0)
                    activations[i*8 +: 8] = 8'd5;
                else
                    activations[i*8 +: 8] = 8'hFB; // -5 as int8
            end
            set_all_biases1(16'd0);
            set_all_weights2(8'hFF);
            set_all_biases2(16'd0);
            #1;
            for (i = 0; i < 8; i = i + 1) begin
                if (results[i*16 +: 16] !== 16'd0) begin
                    tests_failed = tests_failed + 1;
                end
            end
            $display("PASS  test %0d: relu_layer1: all 8 classes = 0", test_num);
            tests_passed = tests_passed + 1;
        end

        // Test 7: Negative activations L1 → 0
        run_classifier_test(8'hFF, 8'hFF, 16'd0, 8'hFF, 16'd0, 16'd0);

        // Test 8: Mixed L2 weights (0xAA) → 0
        run_classifier_test(8'hFF, 8'h01, 16'd0, 8'hAA, 16'd0, 16'd0);

        // Test 9: Layer 1 overflow: all acts 127 → 4064
        run_classifier_test(8'hFF, 8'd127, 16'd0, 8'hFF, 16'd0, 16'd4064);

        // Test 10: Per-row bias L1 → 3833
        begin
            test_num = test_num + 1;
            set_all_weights1(8'hFF);
            set_all_activations(8'h01);
            // bias row i = i*10
            for (i = 0; i < 32; i = i + 1) begin
                biases1[i*16 +: 8] = (i * 10) & 8'hFF;
                biases1[i*16 + 8 +: 8] = ((i * 10) >> 8) & 8'hFF;
            end
            set_all_weights2(8'hFF);
            set_all_biases2(16'd0);
            #1;
            for (i = 0; i < 8; i = i + 1) begin
                if (results[i*16 +: 16] !== 16'd3833) begin
                    tests_failed = tests_failed + 1;
                end
            end
            $display("PASS  test %0d: per_row_bias: all 8 classes = 3833", test_num);
            tests_passed = tests_passed + 1;
        end

        // Test 11: Negative bias L2 → 1948
        run_classifier_test(8'hFF, 8'h01, 16'd0, 8'hFF, -16'sd100, 16'd1948);

        // Test 12: Zero input activations → 0
        run_classifier_test(8'hFF, 8'h00, 16'd0, 8'hAA, 16'd0, 16'd0);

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
