matchGame :: Bool -> Int -> (Bool, Int)
matchGame True n = (True, n)
matchGame False n 
    | 0 <= n && n <= 100 = (True, n * 2)
    | n < 0 && n >= -100 = (True, n * 10)
    | n < -100 || n > 100 = (False, -1)

factorial :: Int -> Int
factorial x
    | x < 0 = -1
    | x == 0 = 1
    | x >= 1 = factorial (x-1) * x

sumDoubles :: [Double] -> Double
sumDoubles [] = 0.0
sumDoubles (x:xs) = x + sumDoubles xs

doubleListLength :: [Double] -> Int
doubleListLength [] = 0
doubleListLength (_:xs) = 1 + doubleListLength xs

doubleMean :: [Double] -> Double
doubleMean [] = 0
doubleMean x = sumDoubles (x) / fromIntegral (doubleListLength (x)) 

stringLength :: String -> Int
stringLength "" = 0
stringLength (x:xs) = 1 + stringLength xs

longestString :: [String] -> String
longestString [] = ""
longestString (x:xs)  
    | stringLength x > stringLength (longestString xs) =  x
    | stringLength x <= stringLength (longestString xs) = longestString xs
