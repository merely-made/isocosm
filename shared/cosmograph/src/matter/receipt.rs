use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::{Stock, StockError};
use crate::schema::Id;
use isometer_core::PartId;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Address {
    Soil([i32; 3]),
    Reserve(Id),
    Part(Id, PartId),
    Dev,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Conversion {
    Synthesis,
    Digestion,
    Mineralization,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Receipt {
    Transfer {
        from: Address,
        to: Address,
        stock: Stock,
    },
    Conversion {
        kind: Conversion,
        from: Address,
        to: Address,
        input: Stock,
        output: Stock,
    },
}

pub type Book = BTreeMap<Address, Stock>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReceiptError {
    MissingAccount(Address),
    BalanceMismatch(Address),
    Stock(StockError),
    InvalidConversion(Conversion),
    ConversionMassMismatch,
    TypedReserve(Address),
}

pub fn reconcile(before: &Book, after: &Book, receipts: &[Receipt]) -> Result<(), ReceiptError> {
    let expected = replay(before, receipts)?;
    validate_book(after)?;
    let addresses = before
        .keys()
        .chain(after.keys())
        .chain(expected.keys())
        .copied()
        .collect::<std::collections::BTreeSet<_>>();
    for address in addresses {
        let expected_stock = expected.get(&address).copied().unwrap_or(Stock::EMPTY);
        let actual_stock = after.get(&address).copied().unwrap_or(Stock::EMPTY);
        if expected_stock != actual_stock {
            return Err(ReceiptError::BalanceMismatch(address));
        }
    }
    Ok(())
}

pub fn replay(before: &Book, receipts: &[Receipt]) -> Result<Book, ReceiptError> {
    validate_book(before)?;
    let mut book = before.clone();
    for receipt in receipts {
        match receipt {
            Receipt::Transfer { from, to, stock } => move_stock(&mut book, *from, *to, *stock)?,
            Receipt::Conversion {
                kind,
                from,
                to,
                input,
                output,
            } => {
                validate_conversion(*kind, *from, *to, *input, *output)?;
                take_from(&mut book, *from, *input)?;
                add_to(&mut book, *to, *output)?;
            },
        }
        validate_book(&book)?;
    }
    Ok(book)
}

fn validate_book(book: &Book) -> Result<(), ReceiptError> {
    for (address, stock) in book {
        if matches!(address, Address::Reserve(_))
            && stock.amounts()[1..].iter().any(|amount| *amount > 0)
        {
            return Err(ReceiptError::TypedReserve(*address));
        }
    }
    Ok(())
}

fn move_stock(
    book: &mut Book,
    from: Address,
    to: Address,
    stock: Stock,
) -> Result<(), ReceiptError> {
    take_from(book, from, stock)?;
    add_to(book, to, stock)
}

fn take_from(book: &mut Book, address: Address, stock: Stock) -> Result<(), ReceiptError> {
    let current = book
        .get(&address)
        .copied()
        .ok_or(ReceiptError::MissingAccount(address))?;
    let remainder = current.checked_sub(stock).map_err(ReceiptError::Stock)?;
    book.insert(address, remainder);
    Ok(())
}

fn add_to(book: &mut Book, address: Address, stock: Stock) -> Result<(), ReceiptError> {
    let current = book.get(&address).copied().unwrap_or(Stock::EMPTY);
    let sum = current.checked_add(stock).map_err(ReceiptError::Stock)?;
    book.insert(address, sum);
    Ok(())
}

fn validate_conversion(
    kind: Conversion,
    from: Address,
    to: Address,
    input: Stock,
    output: Stock,
) -> Result<(), ReceiptError> {
    if input.total() != output.total() {
        return Err(ReceiptError::ConversionMassMismatch);
    }
    let input_amounts = input.amounts();
    let output_amounts = output.amounts();
    match kind {
        Conversion::Synthesis
            if matches!(from, Address::Soil(_))
                && matches!(to, Address::Part(_, _))
                && input_amounts[0] > 0
                && input_amounts[1..].iter().all(|amount| *amount == 0)
                && output_amounts[0] == 0
                && output_amounts[1] > 0
                && output_amounts[2..].iter().all(|amount| *amount == 0) =>
        {
            Ok(())
        },
        Conversion::Digestion
            if matches!(from, Address::Part(_, _))
                && matches!(to, Address::Part(_, _) | Address::Reserve(_))
                && input_amounts[1..].iter().any(|amount| *amount > 0)
                && ((input_amounts[0] == 0
                    && output_amounts[0] == 0
                    && output_amounts[1..].iter().any(|amount| *amount > 0))
                    || (matches!(to, Address::Reserve(_))
                        && output_amounts[0] > 0
                        && output_amounts[1..].iter().all(|amount| *amount == 0))) =>
        {
            Ok(())
        },
        Conversion::Mineralization
            if matches!(to, Address::Soil(_))
                && matches!(from, Address::Part(_, _) | Address::Soil(_))
                && input_amounts[1..].iter().any(|amount| *amount > 0)
                && output_amounts[0] > 0
                && output_amounts[1..].iter().all(|amount| *amount == 0) =>
        {
            Ok(())
        },
        _ => Err(ReceiptError::InvalidConversion(kind)),
    }
}

#[cfg(test)]
mod tests;
