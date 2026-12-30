use core::marker::Destruct;

use array_trait::{
    length::{self, LengthValue},
    same::Same
};

use crate::{Bulk, BulkLength, CollectNearest, DoubleEndedBulk, IntoBulk, Nearest, Rev, SplitBulk};

/// A double-ended bulk with the direction inverted, using a buffer if necessary.
///
/// This `struct` is created by the [`rev_buffered`](Bulk::rev_buffered) method on [`Bulk`]. See its
/// documentation for more.
#[derive(Clone, Debug)]
#[must_use = "bulks are lazy and do nothing unless consumed"]
pub struct RevBuffered<I>
where
    I: CollectNearest
{
    bulk: I
}

impl<I> RevBuffered<I>
where
    I: CollectNearest
{
    pub(crate) const fn new(bulk: I) -> Self
    {
        Self { bulk }
    }

    /// Consumes the `RevBuffered`, returning the inner bulk.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use bulks::*;
    ///
    /// let s = b"foobar";
    /// let mut s2: [_; _] = s.bulk()
    ///     .copied()
    ///     .rev_buffered()
    ///     .into_inner()
    ///     .collect();
    /// assert_eq!(&s2, b"foobar");
    /// ```
    pub const fn into_inner(self) -> I
    {
        let Self { bulk } = self;
        bulk
    }
}

const impl<I> From<RevBuffered<I>> for Rev<I>
where
    I: CollectNearest + [const] DoubleEndedBulk
{
    fn from(value: RevBuffered<I>) -> Self
    {
        value.into_inner().rev()
    }
}
const impl<I> From<Rev<I>> for RevBuffered<I>
where
    I: CollectNearest + [const] DoubleEndedBulk
{
    fn from(value: Rev<I>) -> Self
    {
        value.into_inner().rev_buffered()
    }
}

const impl<I> Default for RevBuffered<I>
where
    I: CollectNearest + [const] Bulk + [const] Default
{
    fn default() -> Self
    {
        I::default().rev_buffered()
    }
}

const trait RevBufferedSpec: [const] Bulk + Sized
{
    type Reversible: DoubleEndedBulk<Item = Self::Item>;

    fn reversible(self) -> Self::Reversible;
}
const impl<I> RevBufferedSpec for I
where
    I: [const] Bulk<Item: [const] Destruct>,
    BulkLength<I>: [const] Nearest
{
    default type Reversible = <<BulkLength<I> as Nearest>::NearestFrom<I> as IntoBulk>::IntoBulk;

    default fn reversible(self) -> Self::Reversible
    {
        unsafe { self.collect_nearest().into_bulk().same().unwrap_unchecked() }
    }
}
const impl<I> RevBufferedSpec for I
where
    I: [const] Bulk<Item: [const] Destruct> + DoubleEndedBulk,
    BulkLength<I>: [const] Nearest
{
    type Reversible = I;

    fn reversible(self) -> Self::Reversible
    {
        self
    }
}

const impl<I> IntoIterator for RevBuffered<I>
where
    I: [const] Bulk<Item: [const] Destruct>,
    BulkLength<I>: [const] Nearest,
    <I as RevBufferedSpec>::Reversible: [const] IntoIterator<IntoIter: [const] Iterator>
{
    type IntoIter = private::IntoIter<I>;
    type Item = I::Item;

    fn into_iter(self) -> Self::IntoIter
    {
        private::IntoIter::new(self.into_inner())
    }
}
const impl<I> Bulk for RevBuffered<I>
where
    I: [const] Bulk<Item: [const] Destruct>,
    BulkLength<I>: [const] Nearest,
    <I as RevBufferedSpec>::Reversible: [const] DoubleEndedBulk
{
    type MaxLength = I::MaxLength;
    type MinLength = I::MinLength;

    fn len(&self) -> usize
    {
        let Self { bulk } = self;
        bulk.len()
    }

    fn is_empty(&self) -> bool
    {
        let Self { bulk } = self;
        bulk.is_empty()
    }

    fn for_each<F>(self, f: F)
    where
        Self: Sized,
        F: [const] FnMut(Self::Item) + [const] Destruct
    {
        let Self { bulk } = self;
        bulk.reversible().rev_for_each(f);
    }

    fn try_for_each<F, R>(self, f: F) -> R
    where
        Self: Sized,
        Self::Item: [const] Destruct,
        F: [const] FnMut(Self::Item) -> R + [const] Destruct,
        R: [const] core::ops::Try<Output = ()>
    {
        let Self { bulk } = self;
        bulk.reversible().try_rev_for_each(f)
    }
}
const impl<I> DoubleEndedBulk for RevBuffered<I>
where
    I: [const] Bulk<Item: [const] Destruct>,
    BulkLength<I>: [const] Nearest,
    <I as RevBufferedSpec>::Reversible: [const] DoubleEndedBulk
{
    fn rev_for_each<F>(self, f: F)
    where
        Self: Sized,
        F: [const] FnMut(Self::Item) + [const] Destruct
    {
        let Self { bulk } = self;
        bulk.for_each(f);
    }

    fn try_rev_for_each<F, R>(self, f: F) -> R
    where
        Self: Sized,
        Self::Item: [const] Destruct,
        F: [const] FnMut(Self::Item) -> R + [const] Destruct,
        R: [const] core::ops::Try<Output = ()>
    {
        let Self { bulk } = self;
        bulk.try_for_each(f)
    }
}
const impl<I, N, L, R> SplitBulk<L> for RevBuffered<I>
where
    I: [const] SplitBulk<R, Item: [const] Destruct, Left: [const] Bulk + CollectNearest, Right: [const] Bulk + CollectNearest>,
    BulkLength<I>: [const] Nearest<Value = N, Metadata = N::Metadata>,
    <I as RevBufferedSpec>::Reversible: [const] DoubleEndedBulk,
    N: LengthValue<SaturatingSub<L> = R>,
    L: LengthValue,
    R: LengthValue
{
    type Left = RevBuffered<I::Right>;
    type Right = RevBuffered<I::Left>;

    fn split_at(Self { bulk }: Self, m: L) -> (Self::Left, Self::Right)
    where
        Self: Sized
    {
        let n = bulk.length();
        let (left, right) = bulk.split_at(length::value::saturating_sub(n, m));
        (right.rev_buffered(), left.rev_buffered())
    }
}

mod private
{
    use crate::{CollectNearest, adapters::rev_buffered::RevBufferedSpec};

    pub struct IntoIter<I>
    where
        I: CollectNearest
    {
        iter: core::iter::Rev<<<I as RevBufferedSpec>::Reversible as IntoIterator>::IntoIter>
    }

    impl<I> IntoIter<I>
    where
        I: CollectNearest
    {
        pub(super) const fn new(iter: I) -> Self
        where
            I: [const] RevBufferedSpec<Reversible: [const] IntoIterator<IntoIter: [const] Iterator>>
        {
            Self {
                iter: iter.reversible().into_iter().rev()
            }
        }
    }

    const impl<I, T> Iterator for IntoIter<I>
    where
        I: CollectNearest,
        core::iter::Rev<<<I as RevBufferedSpec>::Reversible as IntoIterator>::IntoIter>: [const] Iterator<Item = T>
    {
        type Item = T;

        fn next(&mut self) -> Option<Self::Item>
        {
            self.iter.next()
        }
    }

    const impl<I> DoubleEndedIterator for IntoIter<I>
    where
        I: CollectNearest,
        core::iter::Rev<<<I as RevBufferedSpec>::Reversible as IntoIterator>::IntoIter>: [const] DoubleEndedIterator
    {
        fn next_back(&mut self) -> Option<Self::Item>
        {
            self.iter.next_back()
        }
    }

    impl<I> ExactSizeIterator for IntoIter<I>
    where
        I: CollectNearest
    {
        fn len(&self) -> usize
        {
            self.iter.len()
        }
    }
}

#[cfg(test)]
mod test
{
    use crate::*;

    #[test]
    fn it_works()
    {
        let a = [1, 2, 3, 4, 5, 6];
        let b = a.into_bulk().rev_buffered().map(|x| 7 - x).collect_array();

        assert_eq!(a, b);

        let mut n = 0;
        let c = crate::repeat_n_with(
            || {
                n += 1;
                n
            },
            a.bulk().length()
        );
        let d = c.rev_buffered().map(|x| 7 - x).collect_array();

        assert_eq!(b, d)
    }
}
