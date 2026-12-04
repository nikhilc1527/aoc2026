module Main (main) where
import Data.List (transpose, nub)
import Data.List.Split (chunksOf)

part2 :: String -> Int
part2 = part1 . concat . lines

part1 :: String -> Int
part1 = sum . map smallestWidth . lines
  where
    smallestWidth line =
      until (all same . transpose . flip chunksOf line) (1 +) 1
    same = null . drop 1 . nub . filter (/= '?')

main :: IO ()
main = do
  f <- readFile "input.txt"
  print $ part1 f
  print $ part2 f
