
void FUN_6f02f150(void)

{
  float fVar1;
  int iVar2;
  float *pfVar3;
  float *pfVar4;
  float *in_ECX;
  undefined4 local_8;
  
  iVar2 = DAT_6fbb82bc;
  local_8 = DAT_6fbb8238;
  pfVar3 = (float *)FUN_6f0528b0(&local_8);
  fVar1 = *in_ECX;
  pfVar4 = (float *)(iVar2 + 0x6c);
  if ((*(float *)(iVar2 + 0x6c) <= fVar1) && (pfVar4 = in_ECX, *pfVar3 <= fVar1 && fVar1 != *pfVar3)
     ) {
    pfVar4 = pfVar3;
  }
  *in_ECX = *pfVar4;
  pfVar4 = (float *)FUN_6f0528b0(&local_8);
  fVar1 = in_ECX[1];
  if (fVar1 < *(float *)(iVar2 + 0x70)) {
    in_ECX[1] = *(float *)(iVar2 + 0x70);
    return;
  }
  pfVar3 = in_ECX + 1;
  if (*pfVar4 <= fVar1 && fVar1 != *pfVar4) {
    pfVar3 = pfVar4;
  }
  in_ECX[1] = *pfVar3;
  return;
}

