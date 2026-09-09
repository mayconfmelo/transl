use fluent::{FluentArgs, FluentBundle, FluentResource, FluentValue};
use fluent_datetime::{BundleExt, FluentDateTime};
use icu_calendar::Date;
use icu_time::{DateTime, Time};
use std::convert::TryFrom;
use unic_langid::LanguageIdentifier;
use typwire::FromBytes as _;

#[cfg(target_arch = "wasm32")]
use wasm_minimal_protocol::wasm_func;

mod model;
mod util;

use model::*;
use util::*;

#[cfg(target_arch = "wasm32")]
wasm_minimal_protocol::initiate_protocol!();

fn convert_datetime(value: typwire::DateTime) -> Result<FluentValue<'static>, String> {
    let year = value
        .year
        .ok_or_else(|| "datetime is missing year".to_string())?;

    let month = value
        .month
        .ok_or_else(|| "datetime is missing month".to_string())?;

    let day = value
        .day
        .ok_or_else(|| "datetime is missing day".to_string())?;

    let hour = value.hour.unwrap_or(0);
    let minute = value.minute.unwrap_or(0);
    let second = value.second.unwrap_or(0);

    let year = i32::try_from(year)
        .map_err(|_| "datetime year is out of range".to_string())?;

    let month = u8::try_from(month)
        .map_err(|_| "datetime month is out of range".to_string())?;

    let day = u8::try_from(day)
        .map_err(|_| "datetime day is out of range".to_string())?;

    let hour = u8::try_from(hour)
        .map_err(|_| "datetime hour is out of range".to_string())?;

    let minute = u8::try_from(minute)
        .map_err(|_| "datetime minute is out of range".to_string())?;

    let second = u8::try_from(second)
        .map_err(|_| "datetime second is out of range".to_string())?;

    let date = Date::try_new_iso(year, month, day)
        .map_err(|err| format!("invalid datetime date: {err}"))?;

    let time = Time::try_new(hour, minute, second, 0)
        .map_err(|err| format!("invalid datetime time: {err}"))?;

    let datetime = DateTime { date, time };

    Ok(FluentValue::from(FluentDateTime::from(datetime)))
}

#[cfg_attr(target_arch = "wasm32", wasm_func)]
pub fn get_message(config: &[u8]) -> Result<Vec<u8>, String> {
    let Config {
        source,
        msg_id,
        args,
        lang,
    } = Config::from_bytes(config)?;

    let args: FluentArgs<'static> = args
        .into_iter()
        .map(|(k, v)| {
            let value = match v {
                Value::String(s) => FluentValue::String(s.into()),
                Value::Number(n) => FluentValue::Number(n.into()),
                Value::Float(n) => FluentValue::Number(n.into()),
                Value::DateTime(datetime) => convert_datetime(datetime)?,
            };

            Ok::<_, String>((k, value))
        })
        .collect::<Result<FluentArgs<'static>, String>>()?;

    let lang_id: LanguageIdentifier = lang
        .parse()
        .map_err(|_| "Invalid language".to_string())?;

    let mut bundle = FluentBundle::new(vec![lang_id]);

    let res = FluentResource::try_new(source).map_err(|(_, errors)| {
        let errors = errors
            .iter()
            .map(|error| error.to_string())
            .collect::<Vec<_>>()
            .join("; ");
    
        format!("Failed to parse FluentResource: {errors}")
    })?;

    bundle
        .add_resource(res)
        .map_err(|errors| {
            let errors = errors
                .iter()
                .map(|error| error.to_string())
                .collect::<Vec<_>>()
                .join("; ");
    
            format!("Failed to add FluentResource: {errors}")
        })?;
        
    bundle
        .add_builtins()
        .map_err(|_| "Failed to add Fluent builtins".to_string())?;

    bundle
        .add_datetime_support()
        .map_err(|_| "Failed to add DATETIME builtin support".to_string())?;

    let message = bundle
        .get_message(&msg_id)
        .ok_or_else(|| format!("Message '{msg_id}' not found"))?;

    let pattern = message
        .value()
        .ok_or_else(|| format!("Message '{msg_id}' has no value"))?;

    let value = bundle.format_pattern(
        pattern,
        Some(&args),
        &mut vec![],
    );

    cbor_encode(&Some(value)).map_err_to_string()
}