//! Data-type helpers: the strings that phones turn into actions when a code is scanned. They are
//! the counterparts of `QrCode::email()`, `phoneNumber()`, `SMS()`, `geo()`, `wiFi()` and `BTC()`
//! in the PHP package, plus a vCard.
//!
//! ```
//! use laravel_qrcode::{QrCode, payload};
//!
//! let svg = QrCode::new().svg(payload::geo(37.822214, -122.481769)).unwrap();
//! assert!(svg.starts_with("<?xml"));
//! ```

use std::fmt;

/// `mailto:` link with optional subject and body.
#[must_use]
pub fn email(to: &str, subject: Option<&str>, body: Option<&str>) -> String {
    let mut query = Vec::new();

    if let Some(subject) = subject.filter(|value| !value.is_empty()) {
        query.push(format!("subject={}", percent_encode(subject)));
    }

    if let Some(body) = body.filter(|value| !value.is_empty()) {
        query.push(format!("body={}", percent_encode(body)));
    }

    if query.is_empty() {
        format!("mailto:{to}")
    } else {
        format!("mailto:{to}?{}", query.join("&"))
    }
}

/// `tel:` link.
#[must_use]
pub fn phone(number: &str) -> String {
    format!("tel:{number}")
}

/// `sms:` link with an optional message, in the PHP package's `sms:<number>&body=<message>` form.
#[must_use]
pub fn sms(number: &str, message: Option<&str>) -> String {
    match message.filter(|value| !value.is_empty()) {
        Some(message) => format!("sms:{number}&body={message}"),
        None => format!("sms:{number}"),
    }
}

/// `geo:` location.
#[must_use]
pub fn geo(latitude: f64, longitude: f64) -> String {
    format!("geo:{latitude},{longitude}")
}

/// `bitcoin:` payment request. `amount` is passed through as written, for example `"0.01"`.
#[must_use]
pub fn bitcoin(address: &str, amount: Option<&str>, label: Option<&str>, message: Option<&str>) -> String {
    let query: Vec<String> = [("amount", amount), ("label", label), ("message", message)]
        .into_iter()
        .filter_map(|(key, value)| {
            value
                .filter(|v| !v.is_empty())
                .map(|v| format!("{key}={}", percent_encode(v)))
        })
        .collect();

    if query.is_empty() {
        format!("bitcoin:{address}")
    } else {
        format!("bitcoin:{address}?{}", query.join("&"))
    }
}

/// The security type of a Wi-Fi network.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum WifiEncryption {
    /// WPA or WPA2 (`WPA`).
    #[default]
    Wpa,
    /// WEP.
    Wep,
    /// An open network (`nopass`).
    None,
}

/// A Wi-Fi network, rendered as `WIFI:T:WPA;S:ssid;P:password;H:true;;`.
///
/// The password is hidden from `Debug` output.
#[derive(Clone, PartialEq, Eq)]
pub struct Wifi {
    ssid: String,
    password: Option<String>,
    encryption: WifiEncryption,
    hidden: bool,
}

impl Wifi {
    /// A WPA network. Add the password with [`password`](Self::password).
    #[must_use]
    pub fn new(ssid: impl Into<String>) -> Self {
        Self {
            ssid: ssid.into(),
            password: None,
            encryption: WifiEncryption::Wpa,
            hidden: false,
        }
    }

    /// The network password.
    #[must_use]
    pub fn password(mut self, password: impl Into<String>) -> Self {
        self.password = Some(password.into());
        self
    }

    /// The security type.
    #[must_use]
    pub const fn encryption(mut self, encryption: WifiEncryption) -> Self {
        self.encryption = encryption;
        self
    }

    /// Marks the network as hidden.
    #[must_use]
    pub const fn hidden(mut self, hidden: bool) -> Self {
        self.hidden = hidden;
        self
    }
}

impl fmt::Debug for Wifi {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Wifi")
            .field("ssid", &self.ssid)
            .field("password", &self.password.as_ref().map(|_| "<redacted>"))
            .field("encryption", &self.encryption)
            .field("hidden", &self.hidden)
            .finish()
    }
}

impl fmt::Display for Wifi {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("WIFI:")?;

        match self.encryption {
            WifiEncryption::Wpa => f.write_str("T:WPA;")?,
            WifiEncryption::Wep => f.write_str("T:WEP;")?,
            WifiEncryption::None => f.write_str("T:nopass;")?,
        }

        write!(f, "S:{};", escape_wifi(&self.ssid))?;

        if let Some(password) = self
            .password
            .as_deref()
            .filter(|_| self.encryption != WifiEncryption::None)
        {
            write!(f, "P:{};", escape_wifi(password))?;
        }

        if self.hidden {
            f.write_str("H:true;")?;
        }

        f.write_str(";")
    }
}

/// Builds the Wi-Fi string for a WPA network, a shortcut for `Wifi::new(ssid).password(password)`.
#[must_use]
pub fn wifi(ssid: &str, password: &str) -> String {
    Wifi::new(ssid).password(password).to_string()
}

/// A contact card, rendered as vCard 3.0.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct VCard {
    first_name: String,
    last_name: String,
    organization: Option<String>,
    title: Option<String>,
    phone: Option<String>,
    email: Option<String>,
    url: Option<String>,
    address: Option<String>,
}

impl VCard {
    /// A card with the person's name.
    #[must_use]
    pub fn new(first_name: impl Into<String>, last_name: impl Into<String>) -> Self {
        Self {
            first_name: first_name.into(),
            last_name: last_name.into(),
            ..Self::default()
        }
    }

    /// The organization.
    #[must_use]
    pub fn organization(mut self, value: impl Into<String>) -> Self {
        self.organization = Some(value.into());
        self
    }

    /// The job title.
    #[must_use]
    pub fn title(mut self, value: impl Into<String>) -> Self {
        self.title = Some(value.into());
        self
    }

    /// The phone number.
    #[must_use]
    pub fn phone(mut self, value: impl Into<String>) -> Self {
        self.phone = Some(value.into());
        self
    }

    /// The email address.
    #[must_use]
    pub fn email(mut self, value: impl Into<String>) -> Self {
        self.email = Some(value.into());
        self
    }

    /// The website.
    #[must_use]
    pub fn url(mut self, value: impl Into<String>) -> Self {
        self.url = Some(value.into());
        self
    }

    /// A one-line postal address.
    #[must_use]
    pub fn address(mut self, value: impl Into<String>) -> Self {
        self.address = Some(value.into());
        self
    }
}

impl fmt::Display for VCard {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let full_name = format!("{} {}", self.first_name, self.last_name);

        writeln!(f, "BEGIN:VCARD")?;
        writeln!(f, "VERSION:3.0")?;
        writeln!(
            f,
            "N:{};{}",
            escape_vcard(&self.last_name),
            escape_vcard(&self.first_name)
        )?;
        writeln!(f, "FN:{}", escape_vcard(full_name.trim()))?;

        for (key, value) in [
            ("ORG", &self.organization),
            ("TITLE", &self.title),
            ("TEL", &self.phone),
            ("EMAIL", &self.email),
            ("URL", &self.url),
        ] {
            if let Some(value) = value.as_deref().filter(|value| !value.is_empty()) {
                writeln!(f, "{key}:{}", escape_vcard(value))?;
            }
        }

        if let Some(address) = self.address.as_deref().filter(|value| !value.is_empty()) {
            writeln!(f, "ADR:;;{}", escape_vcard(address))?;
        }

        write!(f, "END:VCARD")
    }
}

fn escape_wifi(value: &str) -> String {
    let mut out = String::with_capacity(value.len());

    for character in value.chars() {
        if matches!(character, '\\' | ';' | ',' | ':' | '"') {
            out.push('\\');
        }
        out.push(character);
    }

    out
}

fn escape_vcard(value: &str) -> String {
    let mut out = String::with_capacity(value.len());

    for character in value.chars() {
        match character {
            '\\' | ';' | ',' => {
                out.push('\\');
                out.push(character);
            }
            '\n' => out.push_str("\\n"),
            '\r' => {}
            _ => out.push(character),
        }
    }

    out
}

fn percent_encode(value: &str) -> String {
    let mut out = String::with_capacity(value.len());

    for byte in value.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b'~') {
            out.push(char::from(byte));
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
    }

    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn email_encodes_the_query() {
        assert_eq!(email("a@b.co", None, None), "mailto:a@b.co");
        assert_eq!(
            email("a@b.co", Some("Hi there"), Some("1 & 2")),
            "mailto:a@b.co?subject=Hi%20there&body=1%20%26%202"
        );
    }

    #[test]
    fn simple_links() {
        assert_eq!(phone("+905551112233"), "tel:+905551112233");
        assert_eq!(sms("555", None), "sms:555");
        assert_eq!(sms("555", Some("hello")), "sms:555&body=hello");
        assert_eq!(geo(37.5, -122.25), "geo:37.5,-122.25");
        assert_eq!(bitcoin("addr", Some("0.1"), None, None), "bitcoin:addr?amount=0.1");
    }

    #[test]
    fn wifi_escapes_special_characters_and_hides_the_password_in_debug() {
        let network = Wifi::new("My;Net").password("p:ss\\w0rd").hidden(true);

        assert_eq!(network.to_string(), "WIFI:T:WPA;S:My\\;Net;P:p\\:ss\\\\w0rd;H:true;;");
        assert!(!format!("{network:?}").contains("w0rd"));
        assert_eq!(
            Wifi::new("Open").encryption(WifiEncryption::None).to_string(),
            "WIFI:T:nopass;S:Open;;"
        );
    }

    #[test]
    fn vcard_has_the_required_lines() {
        let card = VCard::new("Ada", "Lovelace")
            .email("ada@example.com")
            .organization("A;B")
            .to_string();

        assert!(card.starts_with("BEGIN:VCARD\nVERSION:3.0\nN:Lovelace;Ada\nFN:Ada Lovelace\n"));
        assert!(card.contains("ORG:A\\;B\n"));
        assert!(card.ends_with("END:VCARD"));
    }
}
