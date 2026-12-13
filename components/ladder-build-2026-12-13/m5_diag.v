module m5_diag (
    input  wire clk,       // 50 MHz single-ended clock from carrier board
    input  wire rst_n,     // Active-low reset from carrier board button
    output wire led_d5,    // LED1 (B13, active low)
    output wire led_d6,    // LED2 (C13, active low)
    output wire led_d7,    // LED3 (D14, active low)
    output wire uart_tx    // UART transmit output for heartbeat 0x55
);

    // Counter for LED blink and UART baud generation
    reg [26:0] ctr = 27'd0;

    // LED and counter logic
    always @(posedge clk) begin
        if (!rst_n) begin
            ctr <= 27'd0;
            led_d5 <= 1'b1;  // LED off (active low)
            led_d6 <= 1'b1;  // LED off (active low)
            led_d7 <= 1'b1;  // LED off (active low)
        end else begin
            ctr <= ctr + 1;
            // LED1 (B13): ~0.75 Hz blink
            led_d5 <= ~ctr[26];
            // LED2 (C13): ~1.5 Hz blink
            led_d6 <= ctr[25];
            // LED3 (D14): ~3 Hz blink
            led_d7 <= ctr[24];
        end
    end

    // UART heartbeat transmitter for 0x55 pattern
    // Simple UART at approximate 9600 baud with 50MHz clock
    localparam CLK_FREQ = 50000000;
    localparam BAUD = 9600;
    localparam DIV = CLK_FREQ / (BAUD * 16);

    reg [15:0] uart_ctr = 16'd0;
    reg [3:0] uart_bit = 4'd0;
    reg uart_idle = 1'b1;

    always @(posedge clk) begin
        if (!rst_n) begin
            uart_ctr <= 16'd0;
            uart_bit <= 4'd0;
            uart_idle <= 1'b1;
        end else begin
            if (uart_idle) begin
                // Start transmission of 0x55 pattern every ~1ms
                if (uart_ctr == 16'd5208) begin  // ~1ms at 9600 baud
                    uart_ctr <= 16'd0;
                    uart_idle <= 1'b0;
                end else begin
                    uart_ctr <= uart_ctr + 1;
                end
            end else begin
                uart_ctr <= uart_ctr + 1;
                if (uart_ctr == 16'd833) begin  // ~1 bit time
                    uart_ctr <= 16'd0;
                    uart_bit <= uart_bit + 4'd1;
                    if (uart_bit == 4'd10) begin
                        uart_idle <= 1'b1;
                        uart_bit <= 4'd0;
                    end
                end
            end
        end
    end

    // UART tx output: 0x55 = 0b01010101, sent LSB first
    // With 1 start bit, 8 data bits, 1 stop bit
    assign uart_tx = uart_idle ? 1'b1 :
                     (uart_bit == 4'd0)  ? 1'b0 :
                     (uart_bit == 4'd1)  ? 1'b1 :
                     (uart_bit == 4'd2)  ? 1'b0 :
                     (uart_bit == 4'd3)  ? 1'b1 :
                     (uart_bit == 4'd4)  ? 1'b0 :
                     (uart_bit == 4'd5)  ? 1'b1 :
                     (uart_bit == 4'd6)  ? 1'b0 :
                     (uart_bit == 4'd7)  ? 1'b1 :
                     (uart_bit == 4'd8)  ? 1'b0 :
                     1'b1;  // stop bit

endmodule