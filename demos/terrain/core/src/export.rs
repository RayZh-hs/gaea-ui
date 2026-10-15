//! Scalar heightmap interchange. These exports do not create Minecraft worlds.
use crate::Heightfield;

fn sample(value: f32) -> u16 {
    (value.clamp(0.0, 1.0) as f64 * 65535.0).round() as u16
}

/// Headerless unsigned 16-bit little-endian samples, row-major X then Z.
pub fn encode_raw16(field: &Heightfield) -> Result<Vec<u8>, String> {
    field.validate()?;
    let bytes = field
        .data
        .len()
        .checked_mul(2)
        .ok_or("Heightmap byte length overflow")?;
    let mut output = Vec::new();
    output
        .try_reserve_exact(bytes)
        .map_err(|e| format!("Cannot allocate export: {e}"))?;
    for v in &field.data {
        output.extend_from_slice(&sample(*v).to_le_bytes());
    }
    Ok(output)
}

/// Netpbm P5 stores 16-bit sample payloads in big-endian order.
pub fn encode_pgm16(field: &Heightfield) -> Result<Vec<u8>, String> {
    field.validate()?;
    let header = format!("P5\n{} {}\n65535\n", field.width, field.height);
    let bytes = field
        .data
        .len()
        .checked_mul(2)
        .and_then(|n| n.checked_add(header.len()))
        .ok_or("Heightmap byte length overflow")?;
    let mut output = Vec::new();
    output
        .try_reserve_exact(bytes)
        .map_err(|e| format!("Cannot allocate export: {e}"))?;
    output.extend_from_slice(header.as_bytes());
    for v in &field.data {
        output.extend_from_slice(&sample(*v).to_be_bytes());
    }
    Ok(output)
}

pub fn try_encode_raw16(field: &Heightfield) -> Result<Vec<u8>, String> {
    encode_raw16(field)
}
pub fn try_encode_pgm16(field: &Heightfield) -> Result<Vec<u8>, String> {
    encode_pgm16(field)
}
