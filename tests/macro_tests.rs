use logkit_macros::try_with_log;
use anyhow::Result;

fn init_tracing() {
    let _ = tracing_subscriber::fmt()
        .with_test_writer()
        .try_init();
}

fn step1() -> Result<i32> {
    Ok(10)
}

fn step2() -> Result<i32> {
    Err(anyhow::anyhow!("step2 error"))
}

#[try_with_log]
fn multi_try_fn() -> Result<i32> {
    let a = step1()?;
    let b = step2()?; 
    Ok(a + b)
}

#[test]
fn test_multi_try_fn() {
    init_tracing();
    let res = multi_try_fn();
    assert!(res.is_err());
    assert_eq!(res.unwrap_err().to_string(), "step2 error");
}