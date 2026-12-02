
pub fn fibo(n: u32) -> u32{
    if n<=1 {
        return n;
    }
    return fibo(n-1)+fibo(n-2);
}