
void FUN_6f773630(undefined4 param_1,undefined4 param_2)

{
  uint local_1c;
  uint local_18;
  undefined4 local_14;
  undefined4 local_10;
  uint local_c;
  uint local_8;
  
  FUN_6f037350();
  local_14 = param_1;
  local_10 = param_2;
  FUN_6f02f150();
  FUN_6f0528b0(DAT_6fbb82bc + 0x70);
  local_8 = ~((int)(local_8 + 0xfd000000 ^ local_8) >> 0x1f) & local_8 + 0xfd800000;
  FUN_6f0528b0(DAT_6fbb82bc + 0x6c);
  local_1c = ~((int)(local_c + 0xfd000000 ^ local_c) >> 0x1f) & local_c + 0xfd800000;
  local_18 = local_8;
  FUN_6f11a450(0);
  FUN_6f11a280(&local_1c,0);
  return;
}

