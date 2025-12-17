// This patch disables SNI validation and allows any (special) characters.
impl<'a> ServerName<'a> {
    /// Creates a `ServerName` from an owned string without validating that it is a valid DNS name.
    ///
    /// If the string is a valid IP address, it is stored as an IP address.
    /// Otherwise, it is stored as a DNS name without checking syntax rules.
    #[cfg(feature = "alloc")]
    pub fn try_from_without_validation(
        s: String,
    ) -> Result<ServerName<'static>, InvalidDnsNameError> {
        if let Ok(ip) = IpAddr::try_from(s.as_str()) {
            return Ok(ServerName::IpAddress(ip));
        }
        Ok(ServerName::DnsName(DnsName(DnsNameInner::Owned(s))))
    }
}
