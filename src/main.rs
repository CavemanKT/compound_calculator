use fltk::{app, button::Button, prelude::*, text::TextEditor, window::Window, frame::Frame};
use std::cell::RefCell;
use std::rc::Rc;

fn main() {
    let app = app::App::default();
    let mut wind = Window::default()
        .with_size(500, 450)
        .with_label("Compound Interest Calculator");

    // Title
    let mut title = Frame::default()
        .with_size(480, 30)
        .with_pos(10, 10)
        .with_label("Compound Interest Calculator");
    title.set_label_size(18);

    // Initial Capital Label & Input
    let _capital_label = Frame::default()
        .with_size(150, 25)
        .with_pos(10, 50)
        .with_label("Initial Capital:");

    let mut capital_input = TextEditor::default()
        .with_size(300, 25)
        .with_pos(170, 50);
    capital_input.set_buffer(fltk::text::TextBuffer::default());
    capital_input.buffer().unwrap().set_text("10000");

    // Profit Percentage Label & Input
    let _percentage_label = Frame::default()
        .with_size(150, 25)
        .with_pos(10, 90)
        .with_label("Profit Percentage (%):");

    let mut percentage_input = TextEditor::default()
        .with_size(300, 25)
        .with_pos(170, 90);
    percentage_input.set_buffer(fltk::text::TextBuffer::default());
    percentage_input.buffer().unwrap().set_text("2");

    // Number of Periods Label & Input
    let _periods_label = Frame::default()
        .with_size(150, 25)
        .with_pos(10, 130)
        .with_label("Number of Periods:");

    let mut periods_input = TextEditor::default()
        .with_size(300, 25)
        .with_pos(170, 130);
    periods_input.set_buffer(fltk::text::TextBuffer::default());
    periods_input.buffer().unwrap().set_text("12");

    // Result Label & Display
    let _result_label = Frame::default()
        .with_size(150, 25)
        .with_pos(10, 170)
        .with_label("Final Amount:");

    let result_display = Rc::new(RefCell::new(
        TextEditor::default()
            .with_size(300, 25)
            .with_pos(170, 170)
    ));
    result_display.borrow_mut().set_buffer(fltk::text::TextBuffer::default());
    result_display.borrow_mut().buffer().unwrap().set_text("0.00");

    // Confirm Button
    let mut confirm_btn = Button::default()
        .with_size(100, 35)
        .with_pos(170, 220)
        .with_label("Confirm");

    // Details Display
    let details_output = Rc::new(RefCell::new(
        TextEditor::default()
            .with_size(480, 120)
            .with_pos(10, 270)
    ));
    details_output.borrow_mut().set_buffer(fltk::text::TextBuffer::default());

    wind.end();
    wind.show();

    // Button click handler
    confirm_btn.set_callback({
        let capital_input = capital_input.clone();
        let percentage_input = percentage_input.clone();
        let periods_input = periods_input.clone();
        let result_display = result_display.clone();
        let details_output = details_output.clone();

        move |_| {
            // Get input values
            let capital_text = capital_input.buffer().unwrap().text();
            let percentage_text = percentage_input.buffer().unwrap().text();
            let periods_text = periods_input.buffer().unwrap().text();

            // Parse inputs
            let initial_capital: f64 = capital_text.trim().parse().unwrap_or(0.0);
            let profit_percentage: f64 = percentage_text.trim().parse().unwrap_or(0.0);
            let num_periods: u32 = periods_text.trim().parse().unwrap_or(0);

            if initial_capital <= 0.0 || profit_percentage <= 0.0 || num_periods == 0 {
                result_display
                    .borrow_mut()
                    .buffer()
                    .unwrap()
                    .set_text("Invalid input!");
                return;
            }

            // Calculate compound interest
            let rate = profit_percentage / 100.0;
            let mut current_amount = initial_capital;
            let mut details = String::new();

            for i in 1..=num_periods {
                let profit = current_amount * rate;
                current_amount += profit;
                details.push_str(&format!(
                    "Period {}: Amount = {:.2}, Profit = {:.2}\n",
                    i, current_amount, profit
                ));
            }

            // Display final result
            result_display
                .borrow_mut()
                .buffer()
                .unwrap()
                .set_text(&format!("{:.2}", current_amount));

            // Display details
            details_output
                .borrow_mut()
                .buffer()
                .unwrap()
                .set_text(&details);
        }
    });

    app.run().unwrap();
}
