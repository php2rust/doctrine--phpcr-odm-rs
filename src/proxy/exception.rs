//! The exceptions of doctrine/common's proxies.
//!
//! Upstream: none

use crate::phpcr_exception_interface::exception_class;

exception_class! {
    /// `Doctrine\Common\Proxy\Exception\InvalidArgumentException`.
    InvalidArgumentException, "Doctrine\\Common\\Proxy\\Exception\\InvalidArgumentException", "InvalidArgumentException"
}

exception_class! {
    /// `Doctrine\Common\Proxy\Exception\OutOfBoundsException`.
    OutOfBoundsException, "Doctrine\\Common\\Proxy\\Exception\\OutOfBoundsException", "OutOfBoundsException"
}

exception_class! {
    /// `Doctrine\Common\Proxy\Exception\UnexpectedValueException`.
    UnexpectedValueException, "Doctrine\\Common\\Proxy\\Exception\\UnexpectedValueException", "UnexpectedValueException"
}
