use double_entry::{Account, Config, Ledger, LedgerError, TransferRequest};

fn config() -> Config {
    Config::new()
        .account("cash", "USD", false)
        .account("savings", "USD", true)
        .account("aud", "AUD", false)
        .transfer("cash", "savings", "deposit")
        .transfer("savings", "cash", "withdraw")
}

fn request(amount: i64, from: &str, to: &str, code: &str, user: &str) -> TransferRequest {
    TransferRequest::new(
        amount,
        Account::new(from, user),
        Account::new(to, user),
        code,
    )
}

#[test]
fn account_line_index_separates_scopes_and_accounts() {
    let mut ledger = Ledger::new(config());
    ledger
        .transfer(request(500, "cash", "savings", "deposit", "user:1"))
        .expect("first");
    ledger
        .transfer(request(100, "cash", "savings", "deposit", "user:2"))
        .expect("second");
    ledger
        .transfer(request(200, "savings", "cash", "withdraw", "user:1"))
        .expect("third");
    let cash_one = Account::new("cash", "user:1");
    let lines = ledger.lines(&cash_one);
    assert_eq!(
        lines.iter().map(|line| line.amount).collect::<Vec<_>>(),
        vec![-500, 200]
    );
    assert_eq!(
        lines
            .iter()
            .map(|line| line.transfer_id)
            .collect::<Vec<_>>(),
        vec![1, 3]
    );
    let cash_two = ledger.lines(&Account::new("cash", "user:2"));
    assert_eq!(cash_two.len(), 1);
    assert_eq!(cash_two[0].balance, -100);
    assert!(ledger.lines(&Account::new("cash", "user:3")).is_empty());
}

#[test]
fn a_transfer_writes_two_lines_and_moves_the_balances() {
    let mut ledger = Ledger::new(config());
    let cash = Account::new("cash", "user:1");
    let savings = Account::new("savings", "user:1");
    let transfer = ledger
        .transfer(request(500, "cash", "savings", "deposit", "user:1"))
        .expect("deposit");
    assert_eq!(transfer.id, 1);
    assert_eq!(transfer.amount, 500);
    assert_eq!(transfer.currency, "USD");
    assert_eq!(transfer.from, cash);
    assert_eq!(transfer.to, savings);
    assert_eq!(transfer.code, "deposit");
    assert_eq!(ledger.balance(&cash), Ok(-500));
    assert_eq!(ledger.balance(&savings), Ok(500));
    assert_eq!(ledger.balance(&Account::new("savings", "user:2")), Ok(0));

    let cash_lines = ledger.lines(&cash);
    assert_eq!(cash_lines.len(), 1);
    assert_eq!(cash_lines[0].amount, -500);
    assert_eq!(cash_lines[0].balance, -500);
    let savings_lines = ledger.lines(&savings);
    assert_eq!(savings_lines.len(), 1);
    assert_eq!(savings_lines[0].amount, 500);
    assert_eq!(savings_lines[0].balance, 500);
    assert_eq!(ledger.all_lines().len(), 2);
    assert_eq!(ledger.transfers().len(), 1);
    let savings_def = ledger.config().account_def("savings").expect("savings");
    assert_eq!(savings_def.currency, "USD");
    assert!(savings_def.positive_only);
}

#[test]
fn running_balances_accumulate_and_total_to_zero() {
    let mut ledger = Ledger::new(config());
    ledger
        .transfer(request(500, "cash", "savings", "deposit", "user:1"))
        .expect("first");
    ledger
        .transfer(request(250, "cash", "savings", "deposit", "user:1"))
        .expect("second");
    ledger
        .transfer(request(200, "savings", "cash", "withdraw", "user:1"))
        .expect("third");
    let cash = Account::new("cash", "user:1");
    let savings = Account::new("savings", "user:1");
    assert_eq!(ledger.balance(&cash), Ok(-550));
    assert_eq!(ledger.balance(&savings), Ok(550));
    let savings_lines = ledger.lines(&savings);
    let savings_balances: Vec<i64> = savings_lines.iter().map(|line| line.balance).collect();
    assert_eq!(savings_balances, vec![500, 750, 550]);
    let cash_lines = ledger.lines(&cash);
    let cash_balances: Vec<i64> = cash_lines.iter().map(|line| line.balance).collect();
    assert_eq!(cash_balances, vec![-500, -750, -550]);
    let total = ledger.balance(&cash).expect("cash") + ledger.balance(&savings).expect("savings");
    assert_eq!(total, 0);
    let ids: Vec<u64> = ledger
        .transfers()
        .iter()
        .map(|transfer| transfer.id)
        .collect();
    assert_eq!(ids, vec![1, 2, 3]);
    assert_eq!(ledger.all_lines().len(), 6);
}

#[test]
fn positive_only_accounts_refuse_a_transfer_that_would_go_negative() {
    let mut ledger = Ledger::new(config());
    ledger
        .transfer(request(500, "cash", "savings", "deposit", "user:1"))
        .expect("deposit");
    ledger
        .transfer(request(200, "savings", "cash", "withdraw", "user:1"))
        .expect("withdraw");
    let cash = Account::new("cash", "user:1");
    let savings = Account::new("savings", "user:1");
    let before_lines = ledger.all_lines().len();
    let before_cash = ledger.balance(&cash);
    let before_savings = ledger.balance(&savings);
    let error = ledger
        .transfer(request(400, "savings", "cash", "withdraw", "user:1"))
        .expect_err("overdraft");
    let expected = LedgerError::InsufficientFunds {
        account: Account::new("savings", "user:1"),
        balance: 300,
        amount: 400,
    };
    assert_eq!(error, expected);
    assert_eq!(ledger.all_lines().len(), before_lines);
    assert_eq!(ledger.balance(&cash), before_cash);
    assert_eq!(ledger.balance(&savings), before_savings);
    assert_eq!(ledger.transfers().len(), 2);
    let next = ledger
        .transfer(request(100, "savings", "cash", "withdraw", "user:1"))
        .expect("next");
    assert_eq!(next.id, 3);
}

#[test]
fn validation_rejects_bad_requests_without_changing_the_ledger() {
    let mut ledger = Ledger::new(config());
    let zero = ledger.transfer(request(0, "cash", "savings", "deposit", "user:1"));
    assert_eq!(zero, Err(LedgerError::InvalidAmount));
    let negative = ledger.transfer(request(-5, "cash", "savings", "deposit", "user:1"));
    assert_eq!(negative, Err(LedgerError::InvalidAmount));
    let same = ledger.transfer(request(10, "cash", "cash", "deposit", "user:1"));
    assert_eq!(same, Err(LedgerError::SameAccount));
    let unknown = ledger.transfer(request(10, "wallet", "savings", "deposit", "user:1"));
    assert_eq!(
        unknown,
        Err(LedgerError::UnknownAccount("wallet".to_string()))
    );
    let not_allowed = LedgerError::TransferNotAllowed {
        from: "savings".to_string(),
        to: "cash".to_string(),
        code: "deposit".to_string(),
    };
    let blocked = ledger.transfer(request(10, "savings", "cash", "deposit", "user:1"));
    assert_eq!(blocked, Err(not_allowed));
    let mismatch = LedgerError::CurrencyMismatch {
        from: "USD".to_string(),
        to: "AUD".to_string(),
    };
    let crossed = ledger.transfer(request(10, "cash", "aud", "deposit", "user:1"));
    assert_eq!(crossed, Err(mismatch));
    assert!(ledger.all_lines().is_empty());
    assert!(ledger.transfers().is_empty());
    assert_eq!(ledger.balance(&Account::new("cash", "user:1")), Ok(0));
    let missing = ledger.balance(&Account::new("wallet", "user:1"));
    assert_eq!(
        missing,
        Err(LedgerError::UnknownAccount("wallet".to_string()))
    );
}

#[test]
fn overflow_is_rejected_without_changing_the_ledger() {
    let mut ledger = Ledger::new(config());
    ledger
        .transfer(request(i64::MAX, "cash", "savings", "deposit", "user:1"))
        .expect("first");
    let second = ledger.transfer(request(i64::MAX, "cash", "savings", "deposit", "user:1"));
    assert_eq!(second, Err(LedgerError::Overflow));
    assert_eq!(
        ledger.balance(&Account::new("cash", "user:1")),
        Ok(-i64::MAX)
    );
    assert_eq!(
        ledger.balance(&Account::new("savings", "user:1")),
        Ok(i64::MAX)
    );
    assert_eq!(ledger.transfers().len(), 1);
}

#[test]
fn metadata_copies_to_both_lines_and_the_transfer() {
    let mut ledger = Ledger::new(config());
    let deposit = request(100, "cash", "savings", "deposit", "user:1").with_metadata("order", "42");
    let transfer = ledger.transfer(deposit).expect("transfer");
    assert_eq!(
        transfer.metadata.get("order").map(String::as_str),
        Some("42")
    );
    let lines = ledger.all_lines();
    assert_eq!(lines.len(), 2);
    assert_eq!(
        lines[0].metadata.get("order").map(String::as_str),
        Some("42")
    );
    assert_eq!(
        lines[1].metadata.get("order").map(String::as_str),
        Some("42")
    );
    assert_eq!(lines[0].currency, "USD");
    assert_eq!(lines[0].code, "deposit");
}

#[test]
fn unscoped_accounts_are_separate_from_scoped_accounts() {
    let mut ledger = Ledger::new(config());
    let deposit = TransferRequest::new(
        10,
        Account::unscoped("cash"),
        Account::unscoped("savings"),
        "deposit",
    );
    ledger.transfer(deposit).expect("unscoped");
    assert_eq!(ledger.balance(&Account::unscoped("cash")), Ok(-10));
    assert_eq!(ledger.balance(&Account::new("cash", "user:1")), Ok(0));
    assert_eq!(Account::unscoped("cash").scope, "");
}
