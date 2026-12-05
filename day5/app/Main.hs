module Main where

import Data.List.Split (splitOn)
import Text.Printf (printf)
import Control.Monad (replicateM)
import Data.HashSet (fromList, HashSet, member, insert, empty)
import qualified Data.HashSet as HashSet

data Op = Oct | Bksp | Arr Char Char | Mult Integer | Digit Integer | Div Integer
  deriving (Show)

parseOp :: String -> Op
parseOp s
  | s == "[bksp]"   = Bksp
  | s == "[oct]"    = Oct
  | length s == 3   = Digit $ read $ [(s !! 1)]
  | (s !! 1) == '*' = Mult  $ read $ [(s !! 2)]
  | (s !! 1) == '/' = Div   $ read $ [(s !! 2)]
  | otherwise       = Arr (s !! 1) (s !! 4)

perform :: Op -> String -> String
perform Oct x = printf "%o" $ (read x :: Integer)
perform Bksp (_:[]) = "0"
perform Bksp x = show $ (`div` 10) $ (read x :: Integer)
perform (Arr a b) x = map (\c -> if c == a then b else c) x
perform (Mult y) x = show $ ((read x :: Integer) * y)
perform (Div y) x = show $ ((read x :: Integer) `div` y)
perform (Digit y) x = show $ ((read x :: Integer) * 10 + y)

findNums :: [Op] -> String -> HashSet String -> HashSet String
findNums ops n s
  | member n s || length n > 4 = s
  | otherwise = foldr ((findNums ops) . flip perform n) (insert n s) ops

part2 :: [Op] -> Integer
part2 ops = sum $ HashSet.map (read :: String -> Integer) $ findNums ops "0" empty

part1 :: [Op] -> Int
part1 ops = sum $ fromList $ map (read :: String -> Int) nums
  where
    nums = foldr perform "0" <$> replicateM 3 ops

main :: IO ()
main = do
  f <- readFile "input.txt"
  let ops = map parseOp $ splitOn " " $ concat $ lines f
  print $ part1 ops
  print $ part2 ops
