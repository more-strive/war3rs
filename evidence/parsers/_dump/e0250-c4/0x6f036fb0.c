
undefined4 FUN_6f036fb0(void)

{
  float *pfVar1;
  undefined4 in_ECX;
  int in_EDX;
  float local_c;
  float local_8;
  
  if ((*(byte *)(in_EDX + 0x4c) & 1) == 0) {
    FUN_6f0529d0(in_ECX);
    if (*(float *)(in_EDX + 0x48) <= local_c) {
      FUN_6f0528b0((undefined4 *)(in_EDX + 0x48));
      pfVar1 = (float *)FUN_6f0528b0(&DAT_6fbb81d4);
      local_c = local_8;
      if (ABS(*pfVar1) < DAT_6fb59470) {
        local_c = DAT_6fbb81d4;
      }
      *(undefined4 *)(in_EDX + 0x40) = *(undefined4 *)(in_EDX + 0x48);
      FUN_6f0351a0();
      FUN_6f035010();
    }
    *(float *)(in_EDX + 0x40) = local_c;
    FUN_6f0351a0();
  }
  return 1;
}

