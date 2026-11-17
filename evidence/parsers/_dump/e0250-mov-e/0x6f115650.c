
undefined4 FUN_6f115650(undefined4 *param_1)

{
  int iVar1;
  undefined4 uVar2;
  undefined4 *puVar3;
  undefined4 *puVar4;
  undefined4 local_24;
  undefined4 local_20;
  undefined1 local_1c [4];
  undefined1 local_18 [4];
  undefined4 local_14;
  undefined4 local_10;
  
  local_14 = *param_1;
  local_10 = param_1[1];
  iVar1 = FUN_6f11b350(&local_14,0x20,0x18,6);
  if (iVar1 == 0) {
    return 0;
  }
  FUN_6f11d5b0();
  uVar2 = FUN_6f10d790(&param_1);
  FUN_6f03ebf0(local_1c,uVar2);
  puVar3 = (undefined4 *)FUN_6f0528b0(local_18);
  puVar4 = (undefined4 *)FUN_6f0528b0(local_1c);
  local_24 = *puVar4;
  local_20 = *puVar3;
  FUN_6f10bf00(&local_24,0);
  FUN_6f11d620();
  return 1;
}

