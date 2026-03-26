import init, { eval_expression } from "./pkg/expr_wasm.js";

async function run() {
    await init();

    console.log(eval_expression("10 < 10"));             // false
    console.log(eval_expression('"a" == "a"'));          // true
    console.log(eval_expression("Math.min(5,6)"));       // 5
    console.log(eval_expression("Math.max(3,1) + 10"));  // 13
    console.log(eval_expression("Math.abs(-9) < 5"));    // false
    console.log("[RA].includes(RA)", eval_expression('["0"].includes("0")'));   // 1
    console.log(eval_expression('!["RA"].includes("RA")'));  // 0
}

run();
