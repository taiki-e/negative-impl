// SPDX-License-Identifier: Apache-2.0 OR MIT

#![allow(dead_code)]

use negative_impl::negative_impl;
use test_helper::assert_value;

mod basic {
    use super::*;

    struct Foo<T>(T);

    #[negative_impl]
    impl<T> !Send for Foo<T> {}
    assert_value!(Foo<()>: !Send);

    #[negative_impl]
    impl<T> !Sync for Foo<T> {}
    assert_value!(Foo<()>: !Sync);

    #[negative_impl]
    impl<T> !Unpin for Foo<T> {}
    assert_value!(Foo<()>: !Unpin);

    #[negative_impl]
    impl<T> !UnwindSafe for Foo<T> {}
    assert_value!(Foo<()>: !UnwindSafe);

    #[negative_impl]
    impl<T> !RefUnwindSafe for Foo<T> {}
    assert_value!(Foo<()>: !RefUnwindSafe);
}
