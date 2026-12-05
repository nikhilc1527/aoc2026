module Main where

import Data.List.Split (splitOn)
import Text.Printf (printf)
import Control.Monad (replicateM)
import Data.HashSet (HashSet, member, insert, empty)
import qualified Data.HashSet as HS

data Op = Oct | Bksp | Arr Char Char | Mult Integer | Digit Integer | Div Integer
  deriving (Show)

parseOp :: String -> Op
parseOp "[bksp]" = Bksp
parseOp "[oct]" = Oct
parseOp [_, c, _] = Digit $ read $ [c]
parseOp [_, '*', c, _] = Mult $ read $ [c]
parseOp [_, '/', c, _] = Div $ read $ [c]
parseOp [_, a, '-', '>', b, _] = Arr a b
parseOp _ = error "unreachable"

perform :: Op -> String -> String
perform = \case
  Oct -> printf "%o" . integer
  Bksp -> \case
    [_] -> "0"
    x -> decimal (`div` 10) x
  Arr a b -> map (\c -> if c == a then b else c)
  Mult y -> decimal (* y)
  Div y -> decimal (`div` y)
  Digit y -> decimal (\x -> x * 10 + y)
  where
    integer = read :: String -> Integer
    decimal f = show . f . integer

findNums :: [Op] -> String -> HashSet String -> HashSet String
findNums ops n s
  | member n s || length n > 4 = s
  | otherwise = foldr ((findNums ops) . flip perform n) (insert n s) ops

part2 :: [Op] -> Integer
part2 ops = sum . HS.map read $ findNums ops "0" empty

part1 :: [Op] -> Integer
part1 = sum . HS.fromList . map (read . foldr perform "0") . replicateM 3

main :: IO ()
main = do
  ops <- map parseOp . splitOn " " . concat . lines <$> readFile "input.txt"
  print $ part1 ops
  print $ part2 ops
