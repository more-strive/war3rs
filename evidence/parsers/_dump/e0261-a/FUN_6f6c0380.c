
void FUN_6f6c0380(void)

{
  undefined1 uVar1;
  undefined4 *in_ECX;
  int iVar2;
  void *local_10;
  undefined1 *puStack_c;
  undefined4 local_8;
  
  local_8 = 0xffffffff;
  puStack_c = &LAB_6f9308f8;
  local_10 = ExceptionList;
  ExceptionList = &local_10;
  FUN_6f6c0790("Units\\UnitUI","unitUIID");
  local_8 = 0;
  *in_ECX = CUnitDB::vftable;
  FUN_6f6c5900("Units\\UnitData");
  FUN_6f6c5900("Units\\UnitBalance");
  FUN_6f6c5900("Units\\UnitAbilities");
  FUN_6f6c5900("Units\\UnitWeapons");
  iVar2 = 0;
  do {
    uVar1 = 0x20 < iVar2;
    if (0x27 < iVar2) {
      uVar1 = 2;
    }
    if (0x3a < iVar2) {
      uVar1 = 3;
    }
    if (0x3c < iVar2) {
      uVar1 = 4;
    }
    FUN_6f6c5880((&PTR_DAT_6fa50f98)[iVar2],uVar1);
    iVar2 = iVar2 + 1;
  } while (iVar2 < 0x42);
  ExceptionList = local_10;
  return;
}

