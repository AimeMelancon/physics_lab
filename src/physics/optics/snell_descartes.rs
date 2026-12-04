use super::RefractiveIndex;

/// Calculates the transmitted angle using Snell's law.
///
/// The incident and transmitted angles are in degrees and are measured from
/// the normal to the interface.
///
/// # Arguments
///
/// - `n1` - Refractive index of the first medium.
/// - `n2` - Refractive index of the second medium.
/// - `incident_angle_degrees` - Incident angle in degrees.
///
/// # Returns
///
/// The transmitted angle in degrees, or an error if the incident angle is
/// invalid or total internal reflection occurs.
///
/// # Examples
///
/// ```ignore
/// let glass = RefractiveIndex::new(1.5)?;
/// let air = RefractiveIndex::new(1.0)?;
/// let transmitted = transmitted_angle(glass, air, 30.0)?;
/// println!("{transmitted:.2}°");
/// # Ok::<(), &'static str>(())
/// ```
pub fn transmitted_angle(
    n1: RefractiveIndex,
    n2: RefractiveIndex,
    incident_angle_degrees: f64,
) -> Result<f64, &'static str> {
    if !incident_angle_degrees.is_finite()
        || !(0.0..=90.0).contains(&incident_angle_degrees)
    {
        return Err("L'angle incident doit être entre 0 et 90 degrés");
    }

    let incident_angle_radians = incident_angle_degrees.to_radians();
    let sin_transmitted = (n1.value() / n2.value()) * incident_angle_radians.sin();

    if sin_transmitted.abs() >= 1.0 {
        return Err("Réflexion totale");
    }

    Ok(sin_transmitted.asin().to_degrees())
}

/// Calculates the critical angle for light going from a higher to a lower
/// refractive index.
///
/// # Arguments
///
/// - `n1` - Refractive index of the first medium.
/// - `n2` - Refractive index of the second medium.
///
/// # Returns
///
/// The critical angle in degrees, or an error if `n1` is not greater than `n2`.
///
/// # Examples
///
/// ```ignore
/// let glass = RefractiveIndex::new(1.5)?;
/// let air = RefractiveIndex::new(1.0)?;
/// let critical = critical_angle(glass, air)?;
/// println!("{critical:.2}°");
/// # Ok::<(), &'static str>(())
/// ```
pub fn critical_angle(n1: RefractiveIndex, n2: RefractiveIndex) -> Result<f64, &'static str> {
    if n1.value() <= n2.value() {
        return Err("L'angle critique existe seulement lorsque n1 > n2");
    }

    Ok((n2.value() / n1.value()).asin().to_degrees())
}
